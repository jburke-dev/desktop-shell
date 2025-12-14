use crate::{
    Command, HyprctlClient, Workspace, client::commands::parse_json_response, types::Client,
};

#[derive(Debug, Clone)]
pub struct GetWorkspaces;

impl Command for GetWorkspaces {
    type Response = Vec<Workspace>;

    fn command_path(&self) -> String {
        "workspaces".to_string()
    }

    fn use_json(&self) -> bool {
        true
    }

    fn parse_response(&self, response: String) -> crate::types::Result<Self::Response> {
        parse_json_response(response)
    }
}

#[derive(Debug, Clone)]
pub struct GetActiveWorkspace;

impl Command for GetActiveWorkspace {
    type Response = Workspace;

    fn command_path(&self) -> String {
        "activeworkspace".to_string()
    }

    fn use_json(&self) -> bool {
        true
    }

    fn parse_response(&self, response: String) -> crate::types::Result<Self::Response> {
        parse_json_response(response)
    }
}

#[derive(Debug, Clone)]
pub struct GetActiveWindow;

impl Command for GetActiveWindow {
    type Response = Client;

    fn command_path(&self) -> String {
        "activewindow".to_string()
    }

    fn use_json(&self) -> bool {
        true
    }

    fn parse_response(&self, response: String) -> crate::types::Result<Self::Response> {
        parse_json_response(response)
    }
}
