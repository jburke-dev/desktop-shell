use std::{
    fs::create_dir_all,
    io::{self, BufReader, prelude::*},
    path::PathBuf,
};

use async_channel::{Receiver, Sender};
use gtk4::gio;
use interprocess::local_socket::{
    GenericFilePath, Listener, ListenerOptions, Stream, ToFsName, prelude::*, traits::ListenerExt,
};

use crate::ipc::commands::Command;

fn get_desktop_request_stream() -> desktop_shell_common::Result<Listener> {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR")?;
    let app_path = PathBuf::from(runtime_dir).join("chesurah-shell");
    create_dir_all(&app_path)?;
    let socket_file = PathBuf::from(app_path)
        .join("requests.sock")
        .to_fs_name::<GenericFilePath>()?;
    let opts = ListenerOptions::new().name(socket_file);
    Ok(opts.create_sync()?)
}

fn handle_error(conn: io::Result<Stream>) -> Option<Stream> {
    match conn {
        Ok(c) => Some(c),
        Err(_) => None,
    }
}

struct DesktopRequestServer {
    sender: Sender<Command>,
    receiver: Receiver<Command>,
}

impl DesktopRequestServer {
    pub fn new() -> Self {
        let (sender, receiver) = async_channel::unbounded();
        Self { sender, receiver }
    }

    pub fn start(&self) -> desktop_shell_common::Result<()> {
        let listener = get_desktop_request_stream()?;
        let sender = self.sender.clone();
        let mut buffer = String::with_capacity(128);
        gio::spawn_blocking(move || {
            for conn in listener.incoming().filter_map(|e| handle_error(e)) {
                let mut conn = BufReader::new(conn);
                if let Ok(_) = conn.read_line(&mut buffer) {
                    let cmd: Command = buffer.parse().unwrap();
                    let _ = sender.send_blocking(cmd);
                    conn.get_mut().write_all(b"OK").unwrap(); // TODO: how to handle appropriately?
                }
                buffer.clear();
            }
        });

        let receiver = self.receiver.clone();
        glib::spawn_future_local(async move { while let Ok(command) = receiver.recv().await {} });
        Ok(())
    }
}
