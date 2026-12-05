use jiff::tz::{Offset, TimeZone};

use super::{Clock, ManualClock, SystemClock};

fn at(day: i8, hour: i8) -> jiff::ZonedDateTime {
    jiff::civil::date(2026, 5, day)
        .at(hour, 0, 0, 0)
        .to_zoned_datetime(TimeZone::fixed(Offset::constant(3)))
        .unwrap()
}

#[test]
fn manual_clock_shows_what_it_is_set_to() {
    let clock = ManualClock::new(at(18, 23));
    assert_eq!(clock.today(), jiff::civil::date(2026, 5, 18));
    clock.set(at(19, 0));
    assert_eq!(clock.now(), at(19, 0));
    assert_eq!(clock.today(), jiff::civil::date(2026, 5, 19));
}

#[test]
fn manual_clock_advances_across_midnight() {
    let clock = ManualClock::new(at(18, 23));
    clock.advance(std::time::Duration::from_secs(3600));
    assert_eq!(clock.now(), at(19, 0));
}

#[test]
fn system_clock_today_is_its_now_date() {
    let clock = SystemClock;
    let (now, today) = (clock.now(), clock.today());
    // Across a midnight between the two calls the date moves on by one day.
    assert!(today == now.date() || Some(today) == now.date().tomorrow().ok());
}
