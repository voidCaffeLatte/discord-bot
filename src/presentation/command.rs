use crate::presentation::common::command_option_extractor;
use crate::presentation::dependencies::Dependencies;
use serenity::all::{CommandInteraction, Context};
use serenity::builder::CreateCommand;

pub mod ai_chat;
pub mod ai_conversation;
pub mod ai_image;
#[cfg(debug_assertions)]
pub mod battle_royale_finish;
pub mod battle_royale_join;
pub mod battle_royale_leave;
pub mod battle_royale_register;
#[cfg(debug_assertions)]
pub mod battle_royale_test_clear;
#[cfg(debug_assertions)]
pub mod battle_royale_test_join;
pub mod battle_royale_unregister;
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
    BattleRoyaleRegister(battle_royale_register::Arguments),
    BattleRoyaleUnregister,
    BattleRoyaleJoin(battle_royale_join::Arguments),
    BattleRoyaleLeave,
    #[cfg(debug_assertions)]
    BattleRoyaleTestJoin(battle_royale_test_join::Arguments),
    #[cfg(debug_assertions)]
    BattleRoyaleTestClear,
    #[cfg(debug_assertions)]
    BattleRoyaleFinish,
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
            "battle-royale-register" => Ok(Self::BattleRoyaleRegister(
                battle_royale_register::parse(&options)?,
            )),
            "battle-royale-unregister" => Ok(Self::BattleRoyaleUnregister),
            "battle-royale-join" => {
                Ok(Self::BattleRoyaleJoin(battle_royale_join::parse(&options)?))
            }
            "battle-royale-leave" => Ok(Self::BattleRoyaleLeave),
            #[cfg(debug_assertions)]
            "battle-royale-test-join" => Ok(Self::BattleRoyaleTestJoin(
                battle_royale_test_join::parse(&options)?,
            )),
            #[cfg(debug_assertions)]
            "battle-royale-test-clear" => Ok(Self::BattleRoyaleTestClear),
            #[cfg(debug_assertions)]
            "battle-royale-finish" => Ok(Self::BattleRoyaleFinish),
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
            Self::BattleRoyaleRegister(arguments) => {
                battle_royale_register::run(
                    &dependencies.register_battle_royale_venue_use_case,
                    &dependencies.battle_royale_announcer,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                    arguments,
                )
                .await
            }
            Self::BattleRoyaleUnregister => {
                battle_royale_unregister::run(
                    &dependencies.unregister_battle_royale_venue_use_case,
                    &dependencies.battle_royale_announcer,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                )
                .await
            }
            Self::BattleRoyaleJoin(arguments) => {
                battle_royale_join::run(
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
                battle_royale_leave::run(
                    &dependencies.leave_battle_royale_use_case,
                    &dependencies.battle_royale_announcer,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                )
                .await
            }
            #[cfg(debug_assertions)]
            Self::BattleRoyaleTestJoin(arguments) => {
                battle_royale_test_join::run(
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
            Self::BattleRoyaleTestClear => {
                battle_royale_test_clear::run(
                    &dependencies.clear_battle_royale_test_combatants_use_case,
                    &dependencies.fluent_proxy,
                    context,
                    interaction,
                )
                .await
            }
            #[cfg(debug_assertions)]
            Self::BattleRoyaleFinish => {
                battle_royale_finish::run(
                    &dependencies.finish_battle_royales_use_case,
                    &dependencies.battle_royale_announcer,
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
    // Fighting a round out by hand and filling a roster with stand-ins are there to try the battle
    // royale out, so a released bot never offers them
    #[cfg_attr(not(debug_assertions), allow(unused_mut))]
    let mut specifications = vec![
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
        battle_royale_register::specification(&dependencies.fluent_proxy),
        battle_royale_unregister::specification(&dependencies.fluent_proxy),
        battle_royale_join::specification(&dependencies.fluent_proxy),
        battle_royale_leave::specification(&dependencies.fluent_proxy),
    ];

    #[cfg(debug_assertions)]
    specifications.extend(vec![
        battle_royale_test_join::specification(&dependencies.fluent_proxy),
        battle_royale_test_clear::specification(&dependencies.fluent_proxy),
        battle_royale_finish::specification(&dependencies.fluent_proxy),
    ]);

    specifications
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

pub type CommandError = anyhow::Error;

pub type CommandResult = Result<(), CommandError>;
