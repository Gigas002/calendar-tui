//! Dates: the first day of a week, the years the calendar reaches, month lengths, and how
//! long until the date can change.

use std::time::Duration;

pub use jiff::civil::{Date, Weekday};

/// The day a week starts on: the first column of a month's grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
#[allow(missing_docs)] // the days of the week
pub enum WeekStart {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl WeekStart {
    /// Every day of the week, from Monday.
    pub const ALL: [WeekStart; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    /// The weekday this week start is.
    pub fn weekday(self) -> Weekday {
        match self {
            Self::Monday => Weekday::Monday,
            Self::Tuesday => Weekday::Tuesday,
            Self::Wednesday => Weekday::Wednesday,
            Self::Thursday => Weekday::Thursday,
            Self::Friday => Weekday::Friday,
            Self::Saturday => Weekday::Saturday,
            Self::Sunday => Weekday::Sunday,
        }
    }

    /// Offset from Monday for column 0 alignment (Monday = 0, Sunday = 6).
    pub fn days_from_monday(self) -> u32 {
        self.weekday().to_monday_zero_offset() as u32
    }

    /// Column index (0–6) for `weekday` when this week start is column 0.
    pub fn column_for(self, weekday: Weekday) -> u32 {
        let delta = weekday.to_monday_zero_offset() as i32 - self.days_from_monday() as i32;
        (((delta % 7) + 7) % 7) as u32
    }
}

/// First and last year the calendar navigates to: one inside jiff's civil date range
/// (-9999..=9999), so every month grid has the neighbouring days that pad it.
pub const MIN_YEAR: i16 = -9998;
/// The last year the calendar navigates to (see [`MIN_YEAR`]).
pub const MAX_YEAR: i16 = 9998;

/// Longest wait between checks of the date: the next midnight is computed from the clock as it
/// is now, and a suspend or a clock change can move midnight closer without waking us.
pub const MAX_DATE_CHECK_INTERVAL: Duration = Duration::from_secs(60);

/// How long to wait from `now` before the date can have changed: until the next local
/// midnight, at most [`MAX_DATE_CHECK_INTERVAL`].
pub fn until_date_check(now: &jiff::ZonedDateTime) -> Duration {
    now.tomorrow()
        .and_then(|next| next.start_of_day())
        .ok()
        .and_then(|midnight| Duration::try_from(now.duration_until(&midnight)).ok())
        .map_or(MAX_DATE_CHECK_INTERVAL, |d| d.min(MAX_DATE_CHECK_INTERVAL))
}

/// How many days `month` of `year` has.
///
/// # Panics
///
/// When `month` isn't 1 to 12 or `year` is outside jiff's range; callers keep both inside.
pub fn days_in_month(year: i16, month: i8) -> i8 {
    Date::new(year, month, 1)
        .expect("valid year/month")
        .days_in_month()
}

/// The date `year`-`month`-`day`, if there is one.
pub fn naive_from_ymd(year: i16, month: i8, day: i8) -> Option<Date> {
    Date::new(year, month, day).ok()
}

#[cfg(test)]
mod tests;
