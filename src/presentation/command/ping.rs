use crate::presentation::command::CommandResult;
use common::fluent_proxy::FluentProxy;
use serenity::all::{
    CommandInteraction, Context, CreateCommand, CreateInteractionResponseFollowup,
};

pub fn specification(fluent_proxy: &FluentProxy) -> CreateCommand {
    let command_description = fluent_proxy.get_message("ping--command--description", None);
    CreateCommand::new("ping").description(command_description)
}

pub async fn run(
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
) -> CommandResult {
    interaction.defer(&context.http).await?;

    let response_message = fluent_proxy.get_message("ping--response--body", None);
    let followup = CreateInteractionResponseFollowup::new().content(response_message);
    interaction.create_followup(&context.http, followup).await?;

    Ok(())
}
