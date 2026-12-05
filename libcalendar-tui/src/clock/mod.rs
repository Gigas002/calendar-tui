//! The clock, a port: the calendar asks it for the date and time instead of reading the
//! system's, so tests set the time they need.

use std::cell::RefCell;
use std::time::Duration;

use jiff::ZonedDateTime;

use crate::date::Date;

#[cfg(test)]
mod tests;

/// Where the date and time come from.
pub trait Clock {
    /// The current date and time in the local time zone.
    fn now(&self) -> ZonedDateTime;

    /// Today's local date.
    fn today(&self) -> Date {
        self.now().date()
    }
}

/// The system's clock, in the system's time zone.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> ZonedDateTime {
        ZonedDateTime::now()
    }
}

/// A clock that shows the time it's set to, for tests.
#[derive(Debug, Clone)]
pub struct ManualClock {
    now: RefCell<ZonedDateTime>,
}

impl ManualClock {
    /// A clock showing `now`.
    pub fn new(now: ZonedDateTime) -> Self {
        Self {
            now: RefCell::new(now),
        }
    }

    /// Sets it to `now`.
    pub fn set(&self, now: ZonedDateTime) {
        *self.now.borrow_mut() = now;
    }

    /// Moves it on by `by`.
    ///
    /// # Panics
    ///
    /// When that leaves jiff's range of times (year 9999), which no test needs.
    pub fn advance(&self, by: Duration) {
        let next = self
            .now
            .borrow()
            .checked_add(by)
            .expect("inside jiff's range");
        self.set(next);
    }
}

impl Clock for ManualClock {
    fn now(&self) -> ZonedDateTime {
        self.now.borrow().clone()
    }
}
