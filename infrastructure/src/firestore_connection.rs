use firestore::gcloud_sdk::{GCP_DEFAULT_SCOPES, GoogleAuthHeaders};
use firestore::{FirestoreDb, FirestoreDbOptions};

/// How many times a read failing transiently is sent again before it is given up on.
const READ_MAX_RETRIES: usize = 3;

/// Connects with a service account key handed over as JSON text, so that the key can be given to
/// a host without a file system of its own to keep it in.
pub async fn connect(
    google_cloud_project_id: &str,
    firestore_database_id: &str,
    service_account_key_json: &str,
) -> anyhow::Result<FirestoreDb> {
    let service_account_key = serde_json::from_str(service_account_key_json)?;
    let google_auth_headers = GoogleAuthHeaders::from_service_account_key(
        service_account_key,
        GCP_DEFAULT_SCOPES.clone(),
    )
    .await?;
    let firestore_db_options = FirestoreDbOptions {
        database_id: firestore_database_id.to_string(),
        max_retries: READ_MAX_RETRIES,
        ..FirestoreDbOptions::new(google_cloud_project_id.to_string())
    };

    Ok(FirestoreDb::with_options_auth(firestore_db_options, google_auth_headers).await?)
}
