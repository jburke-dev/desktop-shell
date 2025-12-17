pub mod client;
pub mod events;
mod sockets;
pub mod types;

pub use client::{
    Dispatch, DispatchCommands, HyprctlClient, commands::Command, dispatch::WorkspaceArg,
};
pub use events::{Event, EventManager, EventType, HyprlandListener};
pub use types::{Error, Result, Workspace};
