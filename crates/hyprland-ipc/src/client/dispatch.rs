pub mod workspace;
use std::fmt;

use crate::{Command, client::commands::SuccessResponse};

pub use crate::client::dispatch::workspace::WorkspaceArg;

pub struct Dispatch<T: fmt::Display> {
    arg: T,
    name: String,
}

impl<T: fmt::Display> Command for Dispatch<T> {
    type Response = SuccessResponse;
}

impl<T: fmt::Display> fmt::Display for Dispatch<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "dispatch {} {}", self.name, self.arg)
    }
}

pub struct DispatchCommands {}

impl DispatchCommands {
    pub fn workspace(arg: WorkspaceArg) -> Dispatch<WorkspaceArg> {
        Dispatch {
            arg,
            name: "workspace".to_string(),
        }
    }
}
