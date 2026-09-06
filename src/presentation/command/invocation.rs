use serenity::all::{CommandInteraction, ResolvedOption, ResolvedValue};

/// The path of the invoked command. Discord nests the options of a sub-command
/// inside an option of its parent, so the path grows as the nesting is peeled.
pub struct CommandInvocation {
    segments: Vec<String>,
}

impl CommandInvocation {
    pub fn new(interaction: &CommandInteraction) -> Self {
        let mut segments = vec![interaction.data.name.clone()];
        let mut options = interaction.data.options();

        while let Some((name, nested_options)) = take_nested_command(&mut options) {
            segments.push(name);
            options = nested_options;
        }

        Self { segments }
    }

    pub fn segments(&self) -> Vec<&str> {
        self.segments.iter().map(String::as_str).collect()
    }

    /// Command path as it is typed on Discord, such as `"ai chat"`.
    pub fn path(&self) -> String {
        self.segments.join(" ")
    }
}

fn take_nested_command<'a>(
    options: &mut Vec<ResolvedOption<'a>>,
) -> Option<(String, Vec<ResolvedOption<'a>>)> {
    let position = options.iter().position(|option| {
        matches!(
            option.value,
            ResolvedValue::SubCommand(_) | ResolvedValue::SubCommandGroup(_)
        )
    })?;

    let option = options.remove(position);
    let name = option.name.to_string();
    match option.value {
        ResolvedValue::SubCommand(nested_options)
        | ResolvedValue::SubCommandGroup(nested_options) => Some((name, nested_options)),
        _ => None,
    }
}
