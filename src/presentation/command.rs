use crate::presentation::command::invocation::CommandInvocation;
use crate::presentation::common::command_option_extractor;
use crate::presentation::dependencies::Dependencies;
use async_trait::async_trait;
use serenity::all::{CommandInteraction, Context};
use serenity::builder::CreateCommand;

pub mod ai_chat;
pub mod ai_conversation;
pub mod ai_image;
pub mod choices;
pub mod invocation;
pub mod ping;
pub mod random_twitch_clip;
pub mod random_you_tube_video;

/// A command interaction parsed into the invoked command and its arguments.
pub enum Command {
    Ping,
}

impl Command {
    pub fn parse(invocation: &CommandInvocation) -> Result<Self, ParseError> {
        let segments = invocation.segments();
        match segments.as_slice() {
            ["ping"] => Ok(Self::Ping),
            _ => Err(ParseError::UnknownCommand(invocation.path())),
        }
    }

    pub async fn run(
        self,
        dependencies: &Dependencies,
        context: &Context,
        interaction: &CommandInteraction,
    ) -> CommandResult {
        match self {
            Self::Ping => ping::run(&dependencies.fluent_proxy, context, interaction).await,
        }
    }
}

pub fn specifications(dependencies: &Dependencies) -> Vec<CreateCommand> {
    vec![ping::specification(&dependencies.fluent_proxy)]
}

#[derive(thiserror::Error, Debug)]
pub enum ParseError {
    #[error("no command is registered for \"{0}\"")]
    UnknownCommand(String),

    #[error("invalid command option")]
    InvalidOption(#[from] command_option_extractor::Error),
}

// Kept until every command is migrated to `Command`.
#[async_trait]
pub trait CommandRunner {
    async fn run(&self, context: &Context, interaction: &CommandInteraction) -> CommandResult;
}

pub trait CommandFactory {
    fn command_name(&self) -> String;

    fn command_specification(&self) -> CreateCommand;

    fn create(&self) -> Box<dyn CommandRunner + Send + Sync>;
}

pub type CommandError = anyhow::Error;

pub type CommandResult = Result<(), CommandError>;
