pub mod client;
pub mod events;
mod sockets;
pub mod types;

pub use client::{HyprctlClient, commands::Command};
pub use events::{Event, EventManager, EventType, HyprlandListener};
pub use types::{Error, Result, Workspace};
