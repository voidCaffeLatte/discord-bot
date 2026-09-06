use common::fluent_proxy::FluentProxy;
use serenity::all::{CommandOptionType, CreateCommandOption};

pub mod register;
pub mod unregister;

pub fn sub_command_group_specification(fluent_proxy: &FluentProxy) -> CreateCommandOption {
    CreateCommandOption::new(
        CommandOptionType::SubCommandGroup,
        "battle-royale",
        fluent_proxy.get_message("admin--command--battle-royale--description", None),
    )
    .add_sub_option(register::sub_command_specification(fluent_proxy))
    .add_sub_option(unregister::sub_command_specification(fluent_proxy))
}
