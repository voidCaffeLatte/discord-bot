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
    Choices(choices::Arguments),
    AIImage(ai_image::Arguments),
    RandomTwitchClip(random_twitch_clip::Arguments),
    RandomYouTubeVideo(random_you_tube_video::Arguments),
    AIChat(ai_chat::Arguments),
    AIConversation(ai_conversation::Arguments),
}

impl Command {
    pub fn parse(invocation: &CommandInvocation<'_>) -> Result<Self, ParseError> {
        let segments = invocation.segments();
        match segments.as_slice() {
            ["ping"] => Ok(Self::Ping),
            ["choices"] => Ok(Self::Choices(choices::parse(invocation.options())?)),
            ["ai-image"] => Ok(Self::AIImage(ai_image::parse(invocation.options())?)),
            ["random-twitch-clip"] => Ok(Self::RandomTwitchClip(random_twitch_clip::parse(
                invocation.options(),
            )?)),
            ["random-youtube-video"] => Ok(Self::RandomYouTubeVideo(random_you_tube_video::parse(
                invocation.options(),
            )?)),
            ["ai-chat"] => Ok(Self::AIChat(ai_chat::parse(invocation.options())?)),
            ["ai-conversation"] => Ok(Self::AIConversation(ai_conversation::parse(
                invocation.options(),
            )?)),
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
            Self::Choices(arguments) => {
                choices::run(&dependencies.fluent_proxy, context, interaction, arguments).await
            }
            Self::AIImage(arguments) => {
                ai_image::run(
                    &dependencies.generate_ai_image_use_case,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                    arguments,
                )
                .await
            }
            Self::RandomTwitchClip(arguments) => {
                random_twitch_clip::run(
                    &dependencies.get_random_twitch_clip_use_case,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                    arguments,
                )
                .await
            }
            Self::RandomYouTubeVideo(arguments) => {
                random_you_tube_video::run(
                    &dependencies.get_random_you_tube_video_use_case,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                    arguments,
                )
                .await
            }
            Self::AIChat(arguments) => {
                ai_chat::run(
                    &dependencies.chat_ai_use_case,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                    arguments,
                )
                .await
            }
            Self::AIConversation(arguments) => {
                ai_conversation::run(
                    &dependencies.chat_ai_characters_use_case,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                    arguments,
                )
                .await
            }
        }
    }
}

pub fn specifications(dependencies: &Dependencies) -> Vec<CreateCommand> {
    vec![
        ping::specification(&dependencies.fluent_proxy),
        choices::specification(&dependencies.fluent_proxy),
        ai_image::specification(&dependencies.fluent_proxy),
        random_twitch_clip::specification(&dependencies.fluent_proxy),
        random_you_tube_video::specification(&dependencies.fluent_proxy),
        ai_chat::specification(
            dependencies.ai_chat_character_repository.as_ref(),
            &dependencies.fluent_proxy,
        ),
        ai_conversation::specification(
            dependencies.ai_chat_character_repository.as_ref(),
            &dependencies.fluent_proxy,
        ),
    ]
}

#[derive(thiserror::Error, Debug)]
pub enum ParseError {
    #[error("no command is registered for \"{0}\"")]
    UnknownCommand(String),

    #[error("invalid command option")]
    InvalidOption(#[from] command_option_extractor::Error),

    #[error("command option \"{0}\" is out of range")]
    OutOfRange(&'static str),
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
