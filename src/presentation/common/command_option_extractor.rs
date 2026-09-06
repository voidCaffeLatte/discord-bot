use crate::presentation::common::serenity_extension::ResolvedValueExtension;
use serenity::all::{ChannelId, ResolvedOption};
use std::collections::HashMap;

pub struct CommandOptionExtractor<'a> {
    map: HashMap<String, &'a ResolvedOption<'a>>,
}

impl<'a> CommandOptionExtractor<'a> {
    pub fn new(options: &'a [ResolvedOption<'a>]) -> Self {
        let map = options
            .iter()
            .map(|opt| (opt.name.to_string(), opt))
            .collect();

        Self { map }
    }

    pub fn get_string(&self, name: &str) -> Result<&str, GetStringError> {
        self.map
            .get(name)
            .ok_or(GetStringError::OptionNotFound(name.to_string()))?
            .value
            .as_string()
            .ok_or(GetStringError::InvalidType {
                option_name: name.to_string(),
                expected: "string",
            })
    }

    pub fn get_channel_id(&self, name: &str) -> Result<ChannelId, GetChannelIdError> {
        self.map
            .get(name)
            .ok_or(GetChannelIdError::OptionNotFound(name.to_string()))?
            .value
            .as_channel()
            .map(|channel| channel.id)
            .ok_or(GetChannelIdError::InvalidType {
                option_name: name.to_string(),
                expected: "channel",
            })
    }

    pub fn get_integer(&self, name: &str) -> Result<i64, GetIntegerError> {
        self.map
            .get(name)
            .ok_or(GetIntegerError::OptionNotFound(name.to_string()))?
            .value
            .as_integer()
            .ok_or(GetIntegerError::InvalidType {
                option_name: name.to_string(),
                expected: "integer",
            })
    }
}

#[derive(thiserror::Error, Debug)]
pub enum GetStringError {
    #[error("option is not found")]
    OptionNotFound(String),

    #[error("invalid type")]
    InvalidType {
        option_name: String,
        expected: &'static str,
    },
}

#[derive(thiserror::Error, Debug)]
pub enum GetIntegerError {
    #[error("option is not found")]
    OptionNotFound(String),

    #[error("invalid type")]
    InvalidType {
        option_name: String,
        expected: &'static str,
    },
}

#[derive(thiserror::Error, Debug)]
pub enum GetChannelIdError {
    #[error("option is not found")]
    OptionNotFound(String),

    #[error("invalid type")]
    InvalidType {
        option_name: String,
        expected: &'static str,
    },
}
