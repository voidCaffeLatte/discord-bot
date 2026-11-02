use crate::repository::firestore_support::{
    from_firestore_instant, into_backoff_error, into_firestore_instant, transaction_options,
};
use application::repository::battle_royale_venue_repository::{
    BattleRoyaleVenueRepository, GetAllError, GetError, RemoveError, SetError,
};
use async_trait::async_trait;
use dashmap::DashMap;
use domain::model::battle_royale_venue::BattleRoyaleVenue;
use firestore::errors::FirestoreError;
use firestore::{FirestoreDb, FirestoreInstant};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

/// Each venue is a document keyed by its guild ID, so that a guild can never hold two venues.
///
/// The venue got for a guild and the venues listed are kept apart with no expiry, since the scheduler
/// asks for both on every tick while they rarely change. Both are dropped whenever a venue is set or
/// removed through this repository, which is enough only while the bot runs as a single process and
/// nothing else writes the documents.
pub struct FirestoreBattleRoyaleVenueRepository {
    firestore_db: FirestoreDb,
    guild_caches: DashMap<String, GuildCache>,
    list_cache: RwLock<ListCache>,
}

/// Outlives the venue it holds, since a get still in flight when the venue goes has to find the
/// generation it started from has passed.
#[derive(Default)]
struct GuildCache {
    generation: u64,
    battle_royale_venue: Option<BattleRoyaleVenue>,
}

#[derive(Default)]
struct ListCache {
    generation: u64,
    battle_royale_venues: Option<Vec<BattleRoyaleVenue>>,
}

impl FirestoreBattleRoyaleVenueRepository {
    const COLLECTION_NAME: &'static str = "battle_royale_venues";

    pub fn new(firestore_db: FirestoreDb) -> Self {
        Self {
            firestore_db,
            guild_caches: DashMap::new(),
            list_cache: RwLock::new(ListCache::default()),
        }
    }

    async fn invalidate_caches(&self, guild_id: &str) {
        {
            let mut guild_cache = self.guild_caches.entry(guild_id.to_string()).or_default();
            guild_cache.generation += 1;
            guild_cache.battle_royale_venue = None;
        }

        let mut list_cache = self.list_cache.write().await;
        list_cache.generation += 1;
        list_cache.battle_royale_venues = None;
    }

    async fn get_document(&self, guild_id: &str) -> Result<BattleRoyaleVenue, GetError> {
        let battle_royale_venue_document = self
            .firestore_db
            .fluent()
            .select()
            .by_id_in(Self::COLLECTION_NAME)
            .obj::<BattleRoyaleVenueDocument>()
            .one(guild_id)
            .await
            .map_err(|error| GetError::Unexpected(error.into()))?
            .ok_or_else(|| GetError::EntryNotFound(guild_id.to_string()))?;

        battle_royale_venue_document
            .try_into()
            .map_err(GetError::Unexpected)
    }

    async fn query_all(&self) -> Result<Vec<BattleRoyaleVenue>, GetAllError> {
        let battle_royale_venue_documents = self
            .firestore_db
            .fluent()
            .select()
            .from(Self::COLLECTION_NAME)
            .obj::<BattleRoyaleVenueDocument>()
            .query()
            .await
            .map_err(|error| GetAllError::Unexpected(error.into()))?;

        battle_royale_venue_documents
            .into_iter()
            .map(BattleRoyaleVenue::try_from)
            .collect::<Result<_, _>>()
            .map_err(GetAllError::Unexpected)
    }

    async fn set_document(&self, battle_royale_venue: BattleRoyaleVenue) -> Result<(), SetError> {
        let battle_royale_venue_document =
            BattleRoyaleVenueDocument::try_from(&battle_royale_venue)
                .map_err(SetError::Unexpected)?;

        self.firestore_db
            .run_transaction_with_options::<_, _, FirestoreError>(
                |firestore_db, transaction| {
                    let result = firestore_db
                        .fluent()
                        .update()
                        .in_col(Self::COLLECTION_NAME)
                        .document_id(&battle_royale_venue_document.guild_id)
                        .object(&battle_royale_venue_document)
                        .add_to_transaction(transaction)
                        .map(|_| ())
                        .map_err(into_backoff_error);
                    Box::pin(async move { result })
                },
                transaction_options(),
            )
            .await
            .map_err(|error| SetError::Unexpected(error.into()))
    }

    async fn remove_document(&self, guild_id: &str) -> Result<(), RemoveError> {
        // The venue is looked up within the transaction deleting it, so that a removal racing
        // another one is told apart from a removal of a venue that was never there
        let is_removed = self
            .firestore_db
            .run_transaction_with_options::<_, _, FirestoreError>(
                |firestore_db, transaction| {
                    let guild_id = guild_id.to_string();
                    Box::pin(async move {
                        let battle_royale_venue_document = firestore_db
                            .fluent()
                            .select()
                            .by_id_in(Self::COLLECTION_NAME)
                            .obj::<BattleRoyaleVenueDocument>()
                            .one(&guild_id)
                            .await
                            .map_err(into_backoff_error)?;
                        if battle_royale_venue_document.is_none() {
                            return Ok(false);
                        }

                        firestore_db
                            .fluent()
                            .delete()
                            .from(Self::COLLECTION_NAME)
                            .document_id(guild_id)
                            .add_to_transaction(transaction)
                            .map_err(into_backoff_error)?;
                        Ok(true)
                    })
                },
                transaction_options(),
            )
            .await
            .map_err(|error| RemoveError::Unexpected(error.into()))?;

        if is_removed {
            Ok(())
        } else {
            Err(RemoveError::EntryNotFound(guild_id.to_string()))
        }
    }
}

#[async_trait]
impl BattleRoyaleVenueRepository for FirestoreBattleRoyaleVenueRepository {
    async fn get(&self, guild_id: &str) -> Result<BattleRoyaleVenue, GetError> {
        let generation = match self.guild_caches.get(guild_id) {
            Some(guild_cache) => {
                if let Some(battle_royale_venue) = &guild_cache.battle_royale_venue {
                    return Ok(battle_royale_venue.clone());
                }
                guild_cache.generation
            }
            None => 0,
        };

        let battle_royale_venue = self.get_document(guild_id).await?;

        // A write finishing while the venue was being read may not be reflected in it, so it is
        // kept only when no write has finished since
        let mut guild_cache = self.guild_caches.entry(guild_id.to_string()).or_default();
        if guild_cache.generation == generation {
            guild_cache.battle_royale_venue = Some(battle_royale_venue.clone());
        }

        Ok(battle_royale_venue)
    }

    async fn get_all(&self) -> Result<Vec<BattleRoyaleVenue>, GetAllError> {
        let generation = {
            let list_cache = self.list_cache.read().await;
            if let Some(battle_royale_venues) = &list_cache.battle_royale_venues {
                return Ok(battle_royale_venues.clone());
            }
            list_cache.generation
        };

        let battle_royale_venues = self.query_all().await?;

        // A write finishing while the venues were being queried may not be reflected in them, so
        // they are kept only when no write has finished since
        let mut list_cache = self.list_cache.write().await;
        if list_cache.generation == generation {
            list_cache.battle_royale_venues = Some(battle_royale_venues.clone());
        }

        Ok(battle_royale_venues)
    }

    // The caches are dropped even when the write fails, since a failure does not tell whether the
    // write reached Firestore, as when the reply to a committed transaction is lost
    async fn set(&self, battle_royale_venue: BattleRoyaleVenue) -> Result<(), SetError> {
        let guild_id = battle_royale_venue.guild_id().to_string();
        let result = self.set_document(battle_royale_venue).await;
        self.invalidate_caches(&guild_id).await;
        result
    }

    async fn remove(&self, guild_id: &str) -> Result<(), RemoveError> {
        let result = self.remove_document(guild_id).await;
        self.invalidate_caches(guild_id).await;
        result
    }
}

#[derive(Serialize, Deserialize)]
struct BattleRoyaleVenueDocument {
    #[serde(alias = "_firestore_id", skip_serializing)]
    guild_id: String,
    announcement_channel_id: String,
    #[serde(with = "firestore::serialize_as_timestamp")]
    registered_at: FirestoreInstant,
}

impl TryFrom<&BattleRoyaleVenue> for BattleRoyaleVenueDocument {
    type Error = anyhow::Error;

    fn try_from(battle_royale_venue: &BattleRoyaleVenue) -> Result<Self, Self::Error> {
        Ok(Self {
            guild_id: battle_royale_venue.guild_id().to_string(),
            announcement_channel_id: battle_royale_venue.announcement_channel_id().to_string(),
            registered_at: into_firestore_instant(battle_royale_venue.registered_at())?,
        })
    }
}

impl TryFrom<BattleRoyaleVenueDocument> for BattleRoyaleVenue {
    type Error = anyhow::Error;

    fn try_from(
        battle_royale_venue_document: BattleRoyaleVenueDocument,
    ) -> Result<Self, Self::Error> {
        Ok(BattleRoyaleVenue::new(
            battle_royale_venue_document.guild_id,
            battle_royale_venue_document.announcement_channel_id,
            from_firestore_instant(&battle_royale_venue_document.registered_at)?,
        ))
    }
}
