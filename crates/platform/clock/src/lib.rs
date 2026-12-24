/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.952077
+ Revised: 	2026/12/24 12:39:18.756292
*/

//! The clock, the same on every target (on the web, the browser's).

use jiff::{Timestamp, Zoned, civil::Weekday, tz::TimeZone};

/// Seconds since the Unix epoch.
#[must_use]
pub fn now_unix() -> i64 {
    Timestamp::now().as_second()
}

/// Today where the person is: the weekday (0 for Monday), the day of the month and the month (1 to 12).
#[must_use]
pub fn today() -> (usize, u32, usize) {
    let date = Zoned::now().date();
    let weekday = date.weekday().since(Weekday::Monday);
    (
        usize::try_from(weekday).unwrap_or(0),
        u32::try_from(date.day()).unwrap_or(1),
        usize::try_from(date.month()).unwrap_or(1),
    )
}

/// The day `at` fell on where the person is: the day of the month, the month (1 to 12) and the year.
#[must_use]
pub fn day_of(at: i64) -> (u32, usize, i16) {
    let moment = Timestamp::from_second(at).unwrap_or_default();
    let date = moment.to_zoned(TimeZone::system()).date();
    (
        u32::try_from(date.day()).unwrap_or(1),
        usize::try_from(date.month()).unwrap_or(1),
        date.year(),
    )
}

/// The time of day at `at` where the person is, as `14:02`.
#[must_use]
pub fn time_of(at: i64) -> String {
    let moment = Timestamp::from_second(at).unwrap_or_default();
    let time = moment.to_zoned(TimeZone::system()).time();
    format!("{:02}:{:02}", time.hour(), time.minute())
}

/// The midnights between two moments where the person is: 0 for the same day, 1 for the next one. Never less than 0.
#[must_use]
pub fn days_between(from: i64, to: i64) -> u32 {
    let date = |at| {
        Timestamp::from_second(at)
            .unwrap_or_default()
            .to_zoned(TimeZone::system())
            .date()
    };
    let days = date(to).since(date(from)).map_or(0, |span| span.get_days());
    u32::try_from(days).unwrap_or(0)
}

/// The moment an RFC 3339 time names, in Unix seconds; `None` when it isn't one.
#[must_use]
pub fn parse_time(text: &str) -> Option<i64> {
    text.parse::<Timestamp>().ok().map(Timestamp::as_second)
}
