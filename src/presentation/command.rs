use crate::presentation::common::command_option_extractor;
use crate::presentation::dependencies::Dependencies;
use serenity::all::{CommandInteraction, Context};
use serenity::builder::CreateCommand;

pub mod ai_chat;
pub mod ai_conversation;
pub mod ai_image;
pub mod choices;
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
    pub fn parse(interaction: &CommandInteraction) -> Result<Self, ParseError> {
        let options = interaction.data.options();
        match interaction.data.name.as_str() {
            "ping" => Ok(Self::Ping),
            "choices" => Ok(Self::Choices(choices::parse(&options)?)),
            "ai-image" => Ok(Self::AIImage(ai_image::parse(&options)?)),
            "random-twitch-clip" => {
                Ok(Self::RandomTwitchClip(random_twitch_clip::parse(&options)?))
            }
            "random-youtube-video" => Ok(Self::RandomYouTubeVideo(random_you_tube_video::parse(
                &options,
            )?)),
            "ai-chat" => Ok(Self::AIChat(ai_chat::parse(&options)?)),
            "ai-conversation" => Ok(Self::AIConversation(ai_conversation::parse(&options)?)),
            name => Err(ParseError::UnknownCommand(name.to_string())),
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
    InvalidStringOption(#[from] command_option_extractor::GetStringError),

    #[error("invalid command option")]
    InvalidIntegerOption(#[from] command_option_extractor::GetIntegerError),

    #[error("command option \"{0}\" is out of range")]
    OutOfRange(&'static str),
}

pub type CommandError = anyhow::Error;

pub type CommandResult = Result<(), CommandError>;
