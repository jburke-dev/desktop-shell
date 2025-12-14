use std::path::PathBuf;

use crate::sockets::Socket;

pub struct Client {
    socket_path: PathBuf,
}

impl Client {
    pub fn new() -> crate::types::Result<Self> {
        let socket_path = Socket::Command.get_socket_path()?;
        Ok(Self { socket_path })
    }
}
