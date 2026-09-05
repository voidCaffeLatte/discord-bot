use chrono::{DateTime, Utc};

#[derive(Clone, Debug)]
pub struct BattleRoyaleVenue {
    guild_id: String,
    announcement_channel_id: String,
    registered_at: DateTime<Utc>,
}

impl BattleRoyaleVenue {
    pub fn new(
        guild_id: String,
        announcement_channel_id: String,
        registered_at: DateTime<Utc>,
    ) -> Self {
        Self {
            guild_id,
            announcement_channel_id,
            registered_at,
        }
    }

    pub fn guild_id(&self) -> &str {
        self.guild_id.as_str()
    }

    pub fn announcement_channel_id(&self) -> &str {
        self.announcement_channel_id.as_str()
    }

    pub fn registered_at(&self) -> &DateTime<Utc> {
        &self.registered_at
    }
}
