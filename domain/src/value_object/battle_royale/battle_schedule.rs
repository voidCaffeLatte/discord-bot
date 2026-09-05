use chrono::{DateTime, TimeDelta, Timelike, Utc};

/// A round is recruited towards a battle held at the same hour every day, so the moment a round
/// opened now is fought at follows from the moment it is opened.
pub struct BattleSchedule;

impl BattleSchedule {
    pub const BATTLE_HOUR_IN_TOKYO: u32 = 21;

    pub fn next_battle_datetime(now: &DateTime<Utc>) -> DateTime<Utc> {
        Self::next_battle_datetime_at_hour(now, Self::BATTLE_HOUR_IN_TOKYO)
    }

    /// Returns the battle moment strictly after the given one, so that a round opened right after
    /// a battle is recruited towards the next day's battle rather than towards the one just fought.
    ///
    /// The battle hour is passed in rather than read from the constant, so that the rule stays
    /// covered whatever hour the constant happens to hold.
    fn next_battle_datetime_at_hour(
        now: &DateTime<Utc>,
        battle_hour_in_tokyo: u32,
    ) -> DateTime<Utc> {
        let battle_datetime_of_today = now
            .with_timezone(&chrono_tz::Asia::Tokyo)
            .with_hour(battle_hour_in_tokyo)
            .and_then(|datetime| datetime.with_minute(0))
            .and_then(|datetime| datetime.with_second(0))
            .and_then(|datetime| datetime.with_nanosecond(0))
            .expect("Asia/Tokyo has no daylight saving time, so a battle hour always exists")
            .with_timezone(&Utc);

        // Today's battle is already fought, so the next one is tomorrow's
        if *now < battle_datetime_of_today {
            battle_datetime_of_today
        } else {
            battle_datetime_of_today + TimeDelta::days(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn tokyo(day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
        chrono_tz::Asia::Tokyo
            .with_ymd_and_hms(2026, 8, day, hour, minute, 0)
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn next_battle_datetime_should_return_today_before_the_battle_hour() {
        assert_eq!(
            BattleSchedule::next_battle_datetime_at_hour(&tokyo(26, 9, 0), 21),
            tokyo(26, 21, 0)
        );
        assert_eq!(
            BattleSchedule::next_battle_datetime_at_hour(&tokyo(26, 20, 59), 21),
            tokyo(26, 21, 0)
        );
    }

    // A round opened once the battle hour has come is the one following that battle, so it is
    // recruited towards tomorrow rather than towards the battle just fought
    #[test]
    fn next_battle_datetime_should_return_tomorrow_from_the_battle_hour_onwards() {
        assert_eq!(
            BattleSchedule::next_battle_datetime_at_hour(&tokyo(26, 21, 0), 21),
            tokyo(27, 21, 0)
        );
        assert_eq!(
            BattleSchedule::next_battle_datetime_at_hour(&tokyo(26, 21, 30), 21),
            tokyo(27, 21, 0)
        );
        assert_eq!(
            BattleSchedule::next_battle_datetime_at_hour(&tokyo(26, 23, 30), 21),
            tokyo(27, 21, 0)
        );
    }

    // Midnight has no earlier moment in its own day, so it always falls on tomorrow
    #[test]
    fn next_battle_datetime_should_handle_a_battle_hour_of_midnight() {
        assert_eq!(
            BattleSchedule::next_battle_datetime_at_hour(&tokyo(26, 0, 0), 0),
            tokyo(27, 0, 0)
        );
        assert_eq!(
            BattleSchedule::next_battle_datetime_at_hour(&tokyo(26, 9, 0), 0),
            tokyo(27, 0, 0)
        );
    }

    #[test]
    fn next_battle_datetime_should_follow_the_scheduled_battle_hour() {
        let next_battle_datetime = BattleSchedule::next_battle_datetime(&tokyo(26, 9, 0));

        assert_eq!(
            next_battle_datetime,
            BattleSchedule::next_battle_datetime_at_hour(
                &tokyo(26, 9, 0),
                BattleSchedule::BATTLE_HOUR_IN_TOKYO
            )
        );
    }
}
