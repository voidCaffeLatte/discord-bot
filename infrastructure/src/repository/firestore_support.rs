use chrono::{DateTime, Utc};
use firestore::errors::{BackoffError, FirestoreError};
use firestore::{FirestoreInstant, FirestoreTransactionOptions};

/// Reads are retried by the client itself, within the limit it was built with; writes run in
/// transactions, which are retried up to this many times when they are aborted by contention or
/// fail transiently.
const TRANSACTION_MAX_RETRIES: usize = 3;

pub(crate) fn transaction_options() -> FirestoreTransactionOptions {
    FirestoreTransactionOptions {
        max_retries: TRANSACTION_MAX_RETRIES,
        ..FirestoreTransactionOptions::default()
    }
}

/// Marks the failures that Firestore deems worth another attempt as transient, so that the
/// transaction running into them is retried rather than given up on.
pub(crate) fn into_backoff_error(error: FirestoreError) -> BackoffError<FirestoreError> {
    match &error {
        FirestoreError::DatabaseError(database_error) if database_error.retry_possible => {
            BackoffError::transient(error)
        }
        _ => BackoffError::permanent(error),
    }
}

pub(crate) fn into_firestore_instant(
    date_time: &DateTime<Utc>,
) -> anyhow::Result<FirestoreInstant> {
    Ok(FirestoreInstant::new(
        date_time.timestamp(),
        i32::try_from(date_time.timestamp_subsec_nanos())?,
    )?)
}

pub(crate) fn from_firestore_instant(
    firestore_instant: &FirestoreInstant,
) -> anyhow::Result<DateTime<Utc>> {
    let nanoseconds = i64::try_from(firestore_instant.as_nanosecond())?;
    Ok(DateTime::from_timestamp_nanos(nanoseconds))
}
