use crate::presentation::common::command_option_extractor;
use crate::presentation::dependencies::Dependencies;
use serenity::all::{CommandInteraction, Context, ResolvedOption, ResolvedValue};
use serenity::builder::CreateCommand;

pub mod admin;
pub mod ai_chat;
pub mod ai_conversation;
pub mod ai_image;
pub mod battle_royale;
pub mod choices;
#[cfg(debug_assertions)]
pub mod debug;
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
    BattleRoyaleJoin(battle_royale::join::Arguments),
    BattleRoyaleLeave,
    AdminBattleRoyaleRegister(admin::battle_royale::register::Arguments),
    AdminBattleRoyaleUnregister,
    #[cfg(debug_assertions)]
    DebugBattleRoyaleJoin(debug::battle_royale::join::Arguments),
    #[cfg(debug_assertions)]
    DebugBattleRoyaleClear,
    #[cfg(debug_assertions)]
    DebugBattleRoyaleFinish,
}

impl Command {
    pub fn parse(interaction: &CommandInteraction) -> Result<Self, ParseError> {
        let (segments, options) = resolve_command_path(interaction);
        match segments.as_slice() {
            ["ping"] => Ok(Self::Ping),
            ["choices"] => Ok(Self::Choices(choices::parse(&options)?)),
            ["ai-image"] => Ok(Self::AIImage(ai_image::parse(&options)?)),
            ["random-twitch-clip"] => {
                Ok(Self::RandomTwitchClip(random_twitch_clip::parse(&options)?))
            }
            ["random-youtube-video"] => Ok(Self::RandomYouTubeVideo(random_you_tube_video::parse(
                &options,
            )?)),
            ["ai-chat"] => Ok(Self::AIChat(ai_chat::parse(&options)?)),
            ["ai-conversation"] => Ok(Self::AIConversation(ai_conversation::parse(&options)?)),
            ["battle-royale", "join"] => Ok(Self::BattleRoyaleJoin(battle_royale::join::parse(
                &options,
            )?)),
            ["battle-royale", "leave"] => Ok(Self::BattleRoyaleLeave),
            ["admin", "battle-royale", "register"] => Ok(Self::AdminBattleRoyaleRegister(
                admin::battle_royale::register::parse(&options)?,
            )),
            ["admin", "battle-royale", "unregister"] => Ok(Self::AdminBattleRoyaleUnregister),
            #[cfg(debug_assertions)]
            ["debug", "battle-royale", "join"] => Ok(Self::DebugBattleRoyaleJoin(
                debug::battle_royale::join::parse(&options)?,
            )),
            #[cfg(debug_assertions)]
            ["debug", "battle-royale", "clear"] => Ok(Self::DebugBattleRoyaleClear),
            #[cfg(debug_assertions)]
            ["debug", "battle-royale", "finish"] => Ok(Self::DebugBattleRoyaleFinish),
            segments => Err(ParseError::UnknownCommand(segments.join(" "))),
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
            Self::BattleRoyaleJoin(arguments) => {
                battle_royale::join::run(
                    &dependencies.join_battle_royale_use_case,
                    &dependencies.battle_royale_announcer,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                    arguments,
                )
                .await
            }
            Self::BattleRoyaleLeave => {
                battle_royale::leave::run(
                    &dependencies.leave_battle_royale_use_case,
                    &dependencies.battle_royale_announcer,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                )
                .await
            }
            Self::AdminBattleRoyaleRegister(arguments) => {
                admin::battle_royale::register::run(
                    &dependencies.register_battle_royale_venue_use_case,
                    &dependencies.battle_royale_announcer,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                    arguments,
                )
                .await
            }
            Self::AdminBattleRoyaleUnregister => {
                admin::battle_royale::unregister::run(
                    &dependencies.unregister_battle_royale_venue_use_case,
                    &dependencies.battle_royale_announcer,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                )
                .await
            }
            #[cfg(debug_assertions)]
            Self::DebugBattleRoyaleJoin(arguments) => {
                debug::battle_royale::join::run(
                    &dependencies.join_battle_royale_for_test_use_case,
                    &dependencies.battle_royale_announcer,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                    arguments,
                )
                .await
            }
            #[cfg(debug_assertions)]
            Self::DebugBattleRoyaleClear => {
                debug::battle_royale::clear::run(
                    &dependencies.clear_battle_royale_test_combatants_use_case,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                )
                .await
            }
            #[cfg(debug_assertions)]
            Self::DebugBattleRoyaleFinish => {
                debug::battle_royale::finish::run(
                    &dependencies.close_battle_royale_use_case,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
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
        battle_royale::specification(&dependencies.fluent_proxy),
        admin::specification(&dependencies.fluent_proxy),
        #[cfg(debug_assertions)]
        debug::specification(&dependencies.fluent_proxy),
    ]
}

/// Discord nests the options of a sub-command inside an option of its parent, so the invoked
/// command is named by the path down that nesting.
fn resolve_command_path(interaction: &CommandInteraction) -> (Vec<&str>, Vec<ResolvedOption<'_>>) {
    let mut segments = vec![interaction.data.name.as_str()];
    let mut options = interaction.data.options();

    while let Some((name, nested_options)) = take_nested_command(&mut options) {
        segments.push(name);
        options = nested_options;
    }

    (segments, options)
}

fn take_nested_command<'a>(
    options: &mut Vec<ResolvedOption<'a>>,
) -> Option<(&'a str, Vec<ResolvedOption<'a>>)> {
    let position = options.iter().position(|option| {
        matches!(
            option.value,
            ResolvedValue::SubCommand(_) | ResolvedValue::SubCommandGroup(_)
        )
    })?;

    let option = options.remove(position);
    match option.value {
        ResolvedValue::SubCommand(nested_options)
        | ResolvedValue::SubCommandGroup(nested_options) => Some((option.name, nested_options)),
        _ => None,
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ParseError {
    #[error("no command is registered for \"{0}\"")]
    UnknownCommand(String),

    #[error("invalid command option")]
    InvalidStringOption(#[from] command_option_extractor::GetStringError),

    #[error("invalid command option")]
    InvalidIntegerOption(#[from] command_option_extractor::GetIntegerError),

    #[error("invalid command option")]
    InvalidChannelOption(#[from] command_option_extractor::GetChannelIdError),

    #[error("command option \"{0}\" is out of range")]
    OutOfRange(&'static str),
}

pub type CommandError = anyhow::Error;

pub type CommandResult = Result<(), CommandError>;
