use common::fluent_proxy::FluentProxy;
use serenity::all::CreateCommand;

pub mod admin_register;
pub mod admin_unregister;
#[cfg(debug_assertions)]
pub mod debug_clear;
#[cfg(debug_assertions)]
pub mod debug_finish;
#[cfg(debug_assertions)]
pub mod debug_join;
pub mod join;
pub mod leave;

pub fn specification(fluent_proxy: &FluentProxy) -> CreateCommand {
    CreateCommand::new("battle-royale")
        .description(fluent_proxy.get_message("battle-royale--command--description", None))
        .dm_permission(false)
        .set_options(vec![
            join::sub_command_specification(fluent_proxy),
            leave::sub_command_specification(fluent_proxy),
        ])
}
