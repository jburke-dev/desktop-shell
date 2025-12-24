use std::{
    collections::HashMap,
    convert::Infallible,
    io::{BufRead, BufReader},
    os::unix::net::UnixStream,
    str::FromStr,
    sync::{Arc, Mutex},
};

use async_channel::{Receiver, Sender};

use crate::sockets::Socket;

macro_rules! define_events {
    (
        $(
            $variant:ident { $( $field:ident : $ty:ty ),* }
        ),+ $(,)?
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum EventType {
            $( $variant, )+
        }

        #[derive(Debug, Clone)]
        pub enum Event {
            $(
                $variant { $( $field : $ty, )* },
            )+
            Unknown { raw: String },
        }

        impl Event {
            pub fn event_type(&self) -> Option<EventType> {
                match self {
                    $(
                        Event::$variant { .. } => Some(EventType::$variant),
                    )+
                    Event::Unknown { .. } => None,
                }
            }
        }
    };
}

define_events! {
    WorkspaceChanged { workspace_name: String },
    WorkspaceChanged2 { workspace_id: i32, workspace_name: String },
    CreateWorkspaceV2 { workspace_id: i32, workspace_name: String },
    DestroyWorkspaceV2 { workspace_id: i32, workspace_name: String },
    FullscreenChanged { fullscreen: bool },
    WindowTitle { address: String },
    WindowTitle2 { address: String, title: String },
    ActiveWindow { class: String, title: String },
    ActiveWindow2 { address: String },
    FocusedMonitor2 { monitor_name: String, workspace_id: i32 }
}

fn split_data(data: &str, count: usize) -> Option<Vec<String>> {
    let parts: Vec<String> = data.splitn(count, ',').map(|s| s.to_string()).collect();
    if parts.len() == count {
        Some(parts)
    } else {
        None
    }
}

macro_rules! parse_field {
    ($val:expr, bool) => {
        match $val.as_str() {
            "1" => Ok(true),
            "0" => Ok(false),
            _ => Err(()),
        }
    };
    ($val:expr, $ty:ty) => {
        $val.parse::<$ty>().map_err(|_| ())
    };
}

macro_rules! parse_events {
    (
        $event_name:expr, $data:expr;
        $(
            $name:literal => $variant:ident { $( $field:ident : $ty:ty ),+ }
        ),+ $(,)?
    ) => {
        match $event_name {
            $(
                $name => {
                    let field_count = [ $( stringify!($field) ),+ ].len();
                    if let Some(parts) = split_data($data, field_count) {
                        let mut iter = parts.into_iter();
                        $(
                            let $field = match parse_field!(iter.next().unwrap(), $ty) {
                                Ok(v) => v,
                                Err(_) => return Ok(Event::Unknown { raw: format!("{}>>{}", $event_name, $data) })
                            };
                        )+
                        Ok(Event::$variant {
                            $(
                                $field,
                            )+
                        })
                    } else {
                        Ok(Event::Unknown { raw: format!("{}>>{}", $event_name, $data) })
                    }
                }
            )+
            _ => Ok(Event::Unknown { raw: format!("{}>>{}", $event_name, $data) })
        }
    };
}

impl FromStr for Event {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some((event_name, data)) = s.split_once(">>") else {
            return Ok(Event::Unknown { raw: s.to_string() });
        };
        parse_events!(
            event_name, data;
            "workspace" => WorkspaceChanged { workspace_name: String },
            "workspacev2" => WorkspaceChanged2 { workspace_id: i32, workspace_name: String },
            "createworkspacev2" => CreateWorkspaceV2 { workspace_id: i32, workspace_name: String },
            "destroyworkspacev2" => DestroyWorkspaceV2 { workspace_id: i32, workspace_name: String },
            "fullscreen" => FullscreenChanged { fullscreen: bool },
            "windowtitle" => WindowTitle { address: String },
            "windowtitlev2" => WindowTitle2 { address: String, title: String },
            "activewindow" => ActiveWindow { class: String, title: String },
            "activewindowv2" => ActiveWindow2 { address: String },
            "focusedmonv2" => FocusedMonitor2 { monitor_name: String, workspace_id: i32 })
    }
}

type Callback = Box<dyn Fn(Event) + 'static>;

#[derive(Clone)]
pub struct EventManager {
    callbacks: Arc<Mutex<HashMap<EventType, Vec<Callback>>>>,
    sender: Sender<Event>,
    receiver: Receiver<Event>,
}

impl EventManager {
    pub fn new() -> Self {
        let (sender, receiver) = async_channel::unbounded();
        Self {
            callbacks: Arc::new(Mutex::new(HashMap::new())),
            sender,
            receiver,
        }
    }

    pub fn subscribe<F>(&self, event_type: EventType, callback: F)
    where
        F: Fn(Event) + 'static,
    {
        let mut callbacks = self.callbacks.lock().unwrap();
        callbacks
            .entry(event_type)
            .or_insert_with(Vec::new)
            .push(Box::new(callback));
    }

    pub fn start(&self) -> desktop_shell_common::Result<()> {
        let event_socket = Socket::Event.get_socket_path()?;
        let sender = self.sender.clone();

        // Blocking I/O thread: reads from socket and sends to channel
        gio::spawn_blocking(move || {
            if let Ok(stream) = UnixStream::connect(event_socket) {
                let reader = BufReader::new(stream);

                for line in reader.lines() {
                    if let Ok(event_str) = line {
                        let event: Event = event_str.parse().unwrap();
                        if event.event_type().is_some() {
                            let _ = sender.send_blocking(event);
                        } else {
                            log::warn!("Failed to parse event line {}", event_str);
                        }
                    } else {
                        log::error!("Failed to read line");
                    }
                }
            } else {
                log::error!("Couldn't connect to event socket");
                // TODO: should this panic?
            }
        });

        // Main loop receiver: receives events and invokes callbacks on main thread
        let receiver = self.receiver.clone();
        let callbacks = self.callbacks.clone();
        glib::spawn_future_local(async move {
            while let Ok(event) = receiver.recv().await {
                let Some(event_type) = event.event_type() else {
                    continue;
                };

                if let Ok(callbacks) = callbacks.lock() {
                    if let Some(handlers) = callbacks.get(&event_type) {
                        for handler in handlers {
                            handler(event.clone());
                        }
                    }
                }
            }
        });

        Ok(())
    }
}

pub trait HyprlandListener {
    fn setup_hyprland(&self, event_manager: EventManager);
}
