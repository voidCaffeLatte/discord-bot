use crate::presentation::command::battle_royale;
use common::fluent_proxy::FluentProxy;
use serenity::all::{CommandOptionType, CreateCommand, CreateCommandOption, Permissions};

/// Gathers what only an administrator may do. Discord grants permissions to a command as a whole,
/// so keeping these apart from the commands the members run is what restricts them.
pub fn specification(fluent_proxy: &FluentProxy) -> CreateCommand {
    let battle_royale_group = CreateCommandOption::new(
        CommandOptionType::SubCommandGroup,
        "battle-royale",
        fluent_proxy.get_message("admin--command--battle-royale--description", None),
    )
    .add_sub_option(battle_royale::admin_register::sub_command_specification(
        fluent_proxy,
    ))
    .add_sub_option(battle_royale::admin_unregister::sub_command_specification(
        fluent_proxy,
    ));

    CreateCommand::new("admin")
        .description(fluent_proxy.get_message("admin--command--description", None))
        .default_member_permissions(Permissions::ADMINISTRATOR)
        .dm_permission(false)
        .set_options(vec![battle_royale_group])
}
