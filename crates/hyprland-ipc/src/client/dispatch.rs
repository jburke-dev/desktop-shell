use crate::Command;

#[derive(Debug, Clone)]
pub struct Dispatch {
    pub action: String,
    pub args: Vec<String>,
}

impl Dispatch {
    pub fn new(action: impl Into<String>) -> Self {
        Self {
            action: action.into(),
            args: Vec::new(),
        }
    }

    pub fn with_args(mut self, args: Vec<String>) -> Self {
        self.args = args;
        self
    }

    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }
}

impl Command for Dispatch {
    type Response = DispatchResponse;

    fn command_path(&self) -> String {
        let args_str = if self.args.is_empty() {
            String::new()
        } else {
            format!(" {}", self.args.join(" "))
        };
        format!("dispatch {}{}", self.action, args_str)
    }

    fn parse_response(&self, response: String) -> crate::types::Result<Self::Response> {
        Ok(DispatchResponse {
            success: response.trim() == "ok",
            message: response,
        })
    }
}

#[derive(Debug)]
pub struct DispatchResponse {
    pub success: bool,
    pub message: String,
}
