use std::{convert::Infallible, str::FromStr};

#[derive(Debug, Clone)]
pub enum Command {
    ToggleLauncher,
    Unknown,
}

impl FromStr for Command {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "toggle-launcher" => Ok(Self::Unknown),
            _ => Ok(Self::Unknown),
        }
    }
}
