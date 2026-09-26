use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::{Mutex, OwnedMutexGuard};

/// Serializes everything that touches one guild's battle royale, so that the round, the combatants
/// entered into it and the guild's champion are only ever read and written by a single task.
///
/// Every use case that takes part in a round holds the guild's lock while it reads state, decides on
/// it and writes it back, which is what keeps a command and the scheduler from losing a combatant
/// entered while the other ran.
///
/// The lock is never held across the generation of a battle, which can take minutes. The round is
/// claimed as fighting before it and settled after it instead, each under a lock of its own, so
/// that every other use case sees the round closed and answers straight away.
///
/// Guilds lock independently of one another, so holding one guild's round never delays another's.
#[derive(Default)]
pub struct BattleRoyaleGuildLock {
    guild_mutexes: DashMap<String, Arc<Mutex<()>>>,
}

impl BattleRoyaleGuildLock {
    pub fn new() -> Self {
        Self::default()
    }

    /// Waits for the guild to be free and holds it until the returned guard is dropped.
    ///
    /// A guild is only ever handed one mutex, so the guard is what every other task waits on.
    pub async fn lock(&self, guild_id: &str) -> OwnedMutexGuard<()> {
        // Cloned out of the map before waiting, so that the map itself is never held across an
        // await and stays open to the guilds locking at the same time
        let guild_mutex = self
            .guild_mutexes
            .entry(guild_id.to_string())
            .or_default()
            .clone();

        guild_mutex.lock_owned().await
    }
}
