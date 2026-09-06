use crate::presentation::command::{CommandResult, ParseError};
use crate::presentation::common::command_option_extractor;
use crate::presentation::common::command_option_extractor::CommandOptionExtractor;
use common::fluent_proxy::FluentProxy;
use fluent::fluent_args;
use rand::prelude::IndexedRandom;
use serenity::all::{
    CommandInteraction, CommandOptionType, Context, CreateCommand, CreateCommandOption,
    CreateInteractionResponseFollowup, ResolvedOption,
};

const MAX_COUNT: u64 = 10;

pub struct Arguments {
    choices: Vec<String>,
    count: usize,
}

pub fn parse(options: &[ResolvedOption<'_>]) -> Result<Arguments, ParseError> {
    let command_option_extractor = CommandOptionExtractor::new(options);

    let choices = (1..=MAX_COUNT)
        .map(|index| format!("choice-{}", index))
        .filter_map(|key| command_option_extractor.get_string(&key).ok())
        .map(str::to_string)
        .collect();

    let count = match command_option_extractor.get_integer("count") {
        Ok(count) => usize::try_from(count).map_err(|_| ParseError::OutOfRange("count"))?,
        Err(command_option_extractor::GetIntegerError::OptionNotFound(_)) => 1,
        Err(error) => return Err(error.into()),
    };

    Ok(Arguments { choices, count })
}

pub fn specification(fluent_proxy: &FluentProxy) -> CreateCommand {
    let mut command_options: Vec<CreateCommandOption> = (1..=MAX_COUNT)
        .map(|index| {
            let fluent_args = fluent_args![
                "index" => index,
            ];
            let command_option_description = fluent_proxy.get_message(
                "choices--command-option--choice--description",
                Some(&fluent_args),
            );

            let command_option = CreateCommandOption::new(
                CommandOptionType::String,
                format!("choice-{}", index),
                command_option_description,
            );

            command_option
                .required(index <= 2)
                .min_length(1)
                .max_length(100)
        })
        .collect();

    let command_description =
        fluent_proxy.get_message("choices--command-option--count--description", None);
    command_options.push(
        CreateCommandOption::new(CommandOptionType::Integer, "count", command_description)
            .required(false)
            .min_int_value(1)
            .max_int_value(MAX_COUNT - 1),
    );

    let command_description = fluent_proxy.get_message("choices--command--description", None);
    CreateCommand::new("choices")
        .description(command_description)
        .set_options(command_options)
}

pub async fn run(
    fluent_proxy: &FluentProxy,
    context: &Context,
    interaction: &CommandInteraction,
    arguments: Arguments,
) -> CommandResult {
    interaction.defer(&context.http).await?;

    let selected_choices: Vec<_> = arguments
        .choices
        .sample(&mut rand::rng(), arguments.count)
        .collect();

    let original_choices_message = arguments
        .choices
        .iter()
        .map(|choice| {
            let fluent_args = fluent_args![
                "choice" => choice.as_str()
            ];
            fluent_proxy.get_message("choices--response--choice", Some(&fluent_args))
        })
        .collect::<Vec<_>>()
        .join("\n");

    let selected_choices_message = selected_choices
        .iter()
        .map(|choice| {
            let fluent_args = fluent_args![
                "choice" => choice.as_str()
            ];
            fluent_proxy.get_message("choices--response--choice", Some(&fluent_args))
        })
        .collect::<Vec<_>>()
        .join("\n");

    let fluent_args = fluent_args![
        "original-choices" => original_choices_message,
        "selected-choices" => selected_choices_message
    ];
    let response_message = fluent_proxy.get_message("choices--response--body", Some(&fluent_args));

    interaction
        .create_followup(
            &context.http,
            CreateInteractionResponseFollowup::new().content(response_message),
        )
        .await?;

    Ok(())
}
