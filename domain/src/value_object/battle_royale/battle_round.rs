/// One scene of the battle, posted as a message of its own.
#[derive(Clone, Debug)]
pub struct BattleRound {
    title: String,
    narrative: String,
}

impl BattleRound {
    pub fn new(title: String, narrative: String) -> Self {
        Self { title, narrative }
    }

    pub fn title(&self) -> &str {
        self.title.as_str()
    }

    pub fn narrative(&self) -> &str {
        self.narrative.as_str()
    }
}
