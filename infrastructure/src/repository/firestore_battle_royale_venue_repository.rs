use crate::repository::firestore_support::{
    from_firestore_instant, into_backoff_error, into_firestore_instant, transaction_options,
};
use application::repository::battle_royale_venue_repository::{
    BattleRoyaleVenueRepository, GetAllError, GetError, RemoveError, SetError,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::model::battle_royale_venue::BattleRoyaleVenue;
use firestore::errors::FirestoreError;
use firestore::{FirestoreDb, FirestoreInstant};
use serde::{Deserialize, Serialize};

/// Each venue is a document keyed by its guild ID, so that a guild can never hold two venues.
pub struct FirestoreBattleRoyaleVenueRepository {
    firestore_db: FirestoreDb,
}

impl FirestoreBattleRoyaleVenueRepository {
    const COLLECTION_NAME: &'static str = "battle_royale_venues";

    pub fn new(firestore_db: FirestoreDb) -> Self {
        Self { firestore_db }
    }
}

#[async_trait]
impl BattleRoyaleVenueRepository for FirestoreBattleRoyaleVenueRepository {
    async fn get(&self, guild_id: &str) -> Result<BattleRoyaleVenue, GetError> {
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

    async fn get_all(&self, _at: &DateTime<Utc>) -> Result<Vec<BattleRoyaleVenue>, GetAllError> {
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

    async fn set(&self, battle_royale_venue: BattleRoyaleVenue) -> Result<(), SetError> {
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

    async fn remove(&self, guild_id: &str) -> Result<(), RemoveError> {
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
