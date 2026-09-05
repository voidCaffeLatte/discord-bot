use chrono::{DateTime, Utc};

/// Shows a moment the way the battle royale talks about time: in the Asia/Tokyo time zone, with the
/// day it falls on.
///
/// Recruiting runs up to a whole day, so the moment a battle starts can be tomorrow's and the time
/// of day alone would not say which day is meant.
pub fn format_datetime_in_tokyo(datetime: &DateTime<Utc>) -> String {
    datetime
        .with_timezone(&chrono_tz::Asia::Tokyo)
        .format("%m/%d %H:%M")
        .to_string()
}
