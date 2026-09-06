use common::fluent_proxy::FluentProxy;
use serenity::all::{CreateCommand, Permissions};

pub mod battle_royale;

/// Gathers what only an administrator may do. Discord grants permissions to a command as a whole,
/// so keeping these apart from the commands the members run is what restricts them.
pub fn specification(fluent_proxy: &FluentProxy) -> CreateCommand {
    CreateCommand::new("admin")
        .description(fluent_proxy.get_message("admin--command--description", None))
        .default_member_permissions(Permissions::ADMINISTRATOR)
        .dm_permission(false)
        .set_options(vec![battle_royale::sub_command_group_specification(
            fluent_proxy,
        )])
}
