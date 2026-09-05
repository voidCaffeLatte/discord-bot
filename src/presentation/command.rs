use async_trait::async_trait;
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
