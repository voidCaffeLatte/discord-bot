use common::fluent_proxy::FluentProxy;
use serenity::all::{CommandOptionType, CreateCommandOption};

pub mod clear;
pub mod finish;
pub mod join;

pub fn sub_command_group_specification(fluent_proxy: &FluentProxy) -> CreateCommandOption {
    CreateCommandOption::new(
        CommandOptionType::SubCommandGroup,
        "battle-royale",
        fluent_proxy.get_message("debug--command--battle-royale--description", None),
    )
    .add_sub_option(join::sub_command_specification(fluent_proxy))
    .add_sub_option(clear::sub_command_specification(fluent_proxy))
    .add_sub_option(finish::sub_command_specification(fluent_proxy))
}
