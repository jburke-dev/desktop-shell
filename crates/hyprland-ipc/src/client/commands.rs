use std::{
    fmt,
    ops::{Deref, DerefMut},
    str::FromStr,
};

use serde::de::DeserializeOwned;

pub trait Command {
    type Response: FromStr<Err = crate::types::Error>;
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
    type Response = SuccessResponse;
}

impl fmt::Display for Keyword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "keyword {} {}", self.keyword, self.value)
    }
}

#[derive(Debug)]
pub struct SuccessResponse {
    pub success: bool,
    pub message: String,
}

impl FromStr for SuccessResponse {
    type Err = crate::types::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            success: s.trim() == "ok",
            message: s.to_string(),
        })
    }
}

pub struct JsonResponse<T>(pub T);

impl<T: DeserializeOwned> FromStr for JsonResponse<T> {
    type Err = crate::types::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(JsonResponse(serde_json::from_str(s)?))
    }
}

impl<T> Deref for JsonResponse<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for JsonResponse<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T: IntoIterator> IntoIterator for JsonResponse<T> {
    type Item = T::Item;
    type IntoIter = T::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a JsonResponse<T>
where
    &'a T: IntoIterator,
{
    type Item = <&'a T as IntoIterator>::Item;

    type IntoIter = <&'a T as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
