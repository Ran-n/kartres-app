/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.952077
+ Revised: 	2026/12/23 07:49:41.952077
*/

//! The clock, the same on every target (on the web, the browser's).

use jiff::{Timestamp, Zoned, civil::Weekday};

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
