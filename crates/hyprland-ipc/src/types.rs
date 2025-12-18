use serde::Deserialize;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Environment variable not set: {0}")]
    EnvVar(#[from] std::env::VarError),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Deserialize, Default)]
pub struct Workspace {
    pub id: i32,
    pub name: String,
    pub monitor: String,
    #[serde(rename = "monitorID")]
    pub monitor_id: i32,
    pub windows: i32,
    #[serde(rename = "hasfullscreen")]
    pub has_fullscreen: bool,
    #[serde(rename = "lastwindow")]
    pub last_window: String,
    #[serde(rename = "lastwindowtitle")]
    pub last_window_title: String,
    #[serde(rename = "ispersistent")]
    pub is_persistent: bool,
}

#[derive(Debug, Deserialize)]
pub struct Client {
    pub address: String,
    pub mapped: bool,
    pub title: String,
    pub class: String,
    pub floating: bool,
    pub pseudo: bool,
    pub monitor: i32,
}
