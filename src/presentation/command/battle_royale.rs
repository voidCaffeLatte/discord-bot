use crate::presentation::command::CommandError;
use common::fluent_proxy::FluentProxy;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateCommand, CreateCommandOption,
    CreateInteractionResponseFollowup, Permissions,
};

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
    let admin_group = CreateCommandOption::new(
        CommandOptionType::SubCommandGroup,
        "admin",
        fluent_proxy.get_message("battle-royale--command--admin--description", None),
    )
    .add_sub_option(admin_register::sub_command_specification(fluent_proxy))
    .add_sub_option(admin_unregister::sub_command_specification(fluent_proxy));

    #[cfg_attr(not(debug_assertions), allow(unused_mut))]
    let mut command_options = vec![
        join::sub_command_specification(fluent_proxy),
        leave::sub_command_specification(fluent_proxy),
        admin_group,
    ];

    // Fighting a round out by hand and filling a roster with stand-ins are there to try the battle
    // royale out, so a released bot never offers them
    #[cfg(debug_assertions)]
    command_options.push(
        CreateCommandOption::new(
            CommandOptionType::SubCommandGroup,
            "debug",
            fluent_proxy.get_message("battle-royale--command--debug--description", None),
        )
        .add_sub_option(debug_join::sub_command_specification(fluent_proxy))
        .add_sub_option(debug_clear::sub_command_specification(fluent_proxy))
        .add_sub_option(debug_finish::sub_command_specification(fluent_proxy)),
    );

    CreateCommand::new("battle-royale")
        .description(fluent_proxy.get_message("battle-royale--command--description", None))
        .dm_permission(false)
        .set_options(command_options)
}

/// Discord grants permissions to a command as a whole, so a sub-command only administrators may
/// run has to turn the others away itself. Replies and answers `false` when the member may not
/// run it.
pub async fn ensure_administrator(
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
) -> Result<bool, CommandError> {
    let is_administrator = interaction
        .member
        .as_ref()
        .and_then(|member| member.permissions)
        .is_some_and(|permissions| permissions.contains(Permissions::ADMINISTRATOR));
    if is_administrator {
        return Ok(true);
    }

    let error_message = fluent_proxy.get_message("battle-royale--error--administrator-only", None);
    interaction
        .create_followup(
            &context.http,
            CreateInteractionResponseFollowup::new().content(error_message),
        )
        .await?;
    Ok(false)
}
