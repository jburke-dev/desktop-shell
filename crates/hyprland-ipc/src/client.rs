pub mod commands;
pub mod dispatch;
pub mod info;

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use crate::client::commands::Command;
use crate::sockets::Socket;

pub struct HyprctlClient {
    socket_path: PathBuf,
}

impl HyprctlClient {
    pub fn new() -> crate::types::Result<Self> {
        let socket_path = Socket::Command.get_socket_path()?;
        Ok(Self { socket_path })
    }

    pub fn send_command<C: Command>(&self, command: C) -> crate::types::Result<C::Response> {
        let mut stream = UnixStream::connect(&self.socket_path)?;

        let command_str = command.format_command();
        stream.write_all(command_str.as_bytes())?;

        let mut reader = BufReader::new(stream);
        let mut response = String::new();
        reader.read_to_string(&mut response)?;

        command.parse_response(response)
    }
}
