use common::fluent_proxy::FluentProxy;
use serenity::all::{CreateCommand, Permissions};

pub mod battle_royale;

/// Gathers what is there to try a feature out. The whole command is compiled out of a release
/// build, so a released bot never offers any of it.
pub fn specification(fluent_proxy: &FluentProxy) -> CreateCommand {
    CreateCommand::new("debug")
        .description(fluent_proxy.get_message("debug--command--description", None))
        .default_member_permissions(Permissions::ADMINISTRATOR)
        .dm_permission(false)
        .set_options(vec![battle_royale::sub_command_group_specification(
            fluent_proxy,
        )])
}
