pub mod commands;
pub mod dispatch;
pub mod info;

use std::io::{BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use crate::client::commands::Command;
pub use crate::client::{
    dispatch::{Dispatch, DispatchCommands, WorkspaceArg},
    info::INFO,
};
use crate::sockets::Socket;

pub struct HyprctlClient {
    socket_path: PathBuf,
}

impl HyprctlClient {
    pub fn new() -> desktop_shell_common::Result<Self> {
        let socket_path = Socket::Command.get_socket_path()?;
        Ok(Self { socket_path })
    }

    pub fn send_command<C: Command + ToString>(
        &self,
        command: C,
    ) -> desktop_shell_common::Result<C::Response> {
        let mut stream = UnixStream::connect(&self.socket_path)?;

        let command_str = command.to_string();
        stream.write_all(command_str.as_bytes())?;

        let mut reader = BufReader::new(stream);
        let mut response = String::new();
        reader.read_to_string(&mut response)?;

        response.parse()
    }
}
