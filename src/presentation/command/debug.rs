use crate::presentation::command::battle_royale;
use common::fluent_proxy::FluentProxy;
use serenity::all::{CommandOptionType, CreateCommand, CreateCommandOption, Permissions};

/// Gathers what is there to try a feature out. The whole command is compiled out of a release
/// build, so a released bot never offers any of it.
pub fn specification(fluent_proxy: &FluentProxy) -> CreateCommand {
    let battle_royale_group = CreateCommandOption::new(
        CommandOptionType::SubCommandGroup,
        "battle-royale",
        fluent_proxy.get_message("debug--command--battle-royale--description", None),
    )
    .add_sub_option(battle_royale::debug_join::sub_command_specification(
        fluent_proxy,
    ))
    .add_sub_option(battle_royale::debug_clear::sub_command_specification(
        fluent_proxy,
    ))
    .add_sub_option(battle_royale::debug_finish::sub_command_specification(
        fluent_proxy,
    ));

    CreateCommand::new("debug")
        .description(fluent_proxy.get_message("debug--command--description", None))
        .default_member_permissions(Permissions::ADMINISTRATOR)
        .dm_permission(false)
        .set_options(vec![battle_royale_group])
}
