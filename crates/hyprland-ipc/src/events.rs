use std::{
    collections::HashMap,
    io::{BufRead, BufReader},
    os::unix::net::UnixStream,
    sync::{Arc, Mutex},
    thread,
};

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
    FullscreenChanged { fullscreen: bool },
    WindowTitle { address: String },
    WindowTitle2 { address: String, title: String },
}

fn split_data(data: &str, count: usize) -> Option<Vec<String>> {
    let parts: Vec<String> = data.splitn(count, ',').map(|s| s.to_string()).collect();
    if parts.len() == count {
        Some(parts)
    } else {
        None
    }
}

macro_rules! parse_events {
    (
        $event_name:expr, $data:expr;
        $(
            $name:literal => $variant:ident { $( $field:ident ),+ }
        ),+ $(,)?
    ) => {
        match $event_name {
            $(
                $name => {
                    let field_count = [ $( stringify!($field) ),+ ].len();
                    if let Some(parts) = split_data($data, field_count) {
                        let mut iter = parts.into_iter();
                        Event::$variant {
                            $(
                                $field: iter.next().unwrap(),
                            )+
                        }
                    } else {
                        Event::Unknown { raw: format!("{}>>{}", $event_name, $data) }
                    }
                }
            )+
            _ => Event::Unknown { raw: format!("{}>>{}", $event_name, $data) }
        }
    };
}

impl Event {
    pub fn parse(line: &str) -> Self {
        let Some((event_name, data)) = line.split_once(">>") else {
            return Event::Unknown {
                raw: line.to_string(),
            };
        };
        if event_name == "fullscreen" {
            return Event::FullscreenChanged {
                fullscreen: data == "1",
            };
        };
        parse_events!(
            event_name, data;
            "workspace" => WorkspaceChanged { workspace_name },
            "windowtitle" => WindowTitle { address },
            "windowtitle2" => WindowTitle2 { address, title })
    }
}

pub fn subscribe<F>(mut callback: F) -> crate::types::Result<()>
where
    F: FnMut(Event) + Send + 'static,
{
    let event_socket = Socket::Event.get_socket_path()?;
    thread::spawn(move || {});
    Ok(())
}

type Callback = Box<dyn Fn(Event) + Send + 'static>;

#[derive(Clone)]
pub struct EventManager {
    callbacks: Arc<Mutex<HashMap<EventType, Vec<Callback>>>>,
}

impl EventManager {
    pub fn new() -> Self {
        Self {
            callbacks: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn subscribe<F>(&self, event_type: EventType, callback: F)
    where
        F: Fn(Event) + Send + 'static,
    {
        let mut callbacks = self.callbacks.lock().unwrap();
        callbacks
            .entry(event_type)
            .or_insert_with(Vec::new)
            .push(Box::new(callback));
    }

    pub fn start(&self) -> crate::types::Result<()> {
        let event_socket = Socket::Event.get_socket_path()?;
        let callbacks = self.callbacks.clone();

        thread::spawn(move || {
            let stream = UnixStream::connect(event_socket).unwrap();
            let reader = BufReader::new(stream);

            for line in reader.lines() {
                if let Ok(event_str) = line {
                    let event = Event::parse(&event_str);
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
            }
        });
        Ok(())
    }
}
