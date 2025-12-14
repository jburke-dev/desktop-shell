use serde::de::DeserializeOwned;

pub trait Command {
    type Response;

    fn command_path(&self) -> String;

    fn use_json(&self) -> bool {
        false
    }

    fn format_command(&self) -> String {
        if self.use_json() {
            format!("j/{}", self.command_path())
        } else {
            format!("/{}", self.command_path())
        }
    }

    fn parse_response(&self, response: String) -> crate::types::Result<Self::Response>;
}

pub fn parse_json_response<T: DeserializeOwned>(response: String) -> crate::types::Result<T> {
    Ok(serde_json::from_str(&response)?)
}

#[derive(Debug, Clone)]
pub struct Keyword {
    pub keyword: String,
    pub value: String,
}

impl Keyword {
    pub fn new(keyword: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            keyword: keyword.into(),
            value: value.into(),
        }
    }
}

impl Command for Keyword {
    type Response = KeywordResponse;

    fn command_path(&self) -> String {
        format!("keyword {} {}", self.keyword, self.value)
    }

    fn parse_response(&self, response: String) -> crate::types::Result<Self::Response> {
        Ok(KeywordResponse {
            success: response.trim() == "ok",
            message: response,
        })
    }
}

#[derive(Debug)]
pub struct KeywordResponse {
    pub success: bool,
    pub message: String,
}
