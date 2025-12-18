use std::{fmt, marker::PhantomData};

use crate::{Command, Workspace, client::commands::JsonResponse, types::Client};

pub struct Info<T: serde::de::DeserializeOwned> {
    path: &'static str,
    _phantom: PhantomData<T>,
}

impl<T: serde::de::DeserializeOwned> Info<T> {
    pub(crate) const fn new(path: &'static str) -> Self {
        Self {
            path,
            _phantom: PhantomData,
        }
    }
}

impl<T: serde::de::DeserializeOwned> fmt::Display for Info<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "j/{}", self.path)
    }
}

impl<T: serde::de::DeserializeOwned> Command for Info<T> {
    type Response = JsonResponse<T>;
}

pub struct InfoCommands {
    pub workspaces: Info<Vec<Workspace>>,
    pub active_workspace: Info<Workspace>,
    pub active_window: Info<Client>,
}

pub const INFO: InfoCommands = InfoCommands {
    workspaces: Info::new("workspaces"),
    active_workspace: Info::new("activeworkspace"),
    active_window: Info::new("activewindow"),
};
