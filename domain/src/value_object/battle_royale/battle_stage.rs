/// The place the battle royale is fought in.
#[derive(Clone, Debug)]
pub struct BattleStage {
    title: String,
    description: String,
}

impl BattleStage {
    pub fn new(title: String, description: String) -> Self {
        Self { title, description }
    }

    pub fn title(&self) -> &str {
        self.title.as_str()
    }

    pub fn description(&self) -> &str {
        self.description.as_str()
    }
}
