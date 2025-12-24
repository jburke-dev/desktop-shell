use std::path::PathBuf;

pub enum Socket {
    Command,
    Event,
}

impl Socket {
    fn filename(&self) -> &'static str {
        match self {
            Socket::Command => ".socket.sock",
            Socket::Event => ".socket2.sock",
        }
    }

    pub fn get_socket_path(&self) -> desktop_shell_common::Result<PathBuf> {
        let runtime_dir = std::env::var("XDG_RUNTIME_DIR")?;
        let hypr_instance = std::env::var("HYPRLAND_INSTANCE_SIGNATURE")?;
        let socket_path = PathBuf::from(runtime_dir)
            .join("hypr")
            .join(hypr_instance)
            .join(self.filename());
        Ok(socket_path)
    }
}
