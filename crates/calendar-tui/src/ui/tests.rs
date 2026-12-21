use std::time::Duration;

use calendar_tui_core::clock::ManualClock;
use calendar_tui_core::date::{Date, MAX_DATE_CHECK_INTERVAL};
use jiff::tz::{Offset, TimeZone};

use super::input::Key;
use super::{Flow, Screen, run};
use crate::testing::{Scripted, Step};

/// Records what the loop hands it; `q` quits.
#[derive(Default)]
struct Probe {
    keys: Vec<(Key, Date)>,
    today: Option<Date>,
}

impl Screen for Probe {
    fn key(&mut self, key: Key, today: Date) -> Flow {
        self.keys.push((key, today));
        if key == Key::Char('q') {
            Flow::Quit
        } else {
            Flow::Continue
        }
    }

    fn set_today(&mut self, today: Date) -> bool {
        let changed = self.today != Some(today);
        self.today = Some(today);
        changed
    }
}

fn clock_at(hour: i8, minute: i8, second: i8) -> ManualClock {
    ManualClock::new(
        jiff::civil::date(2026, 5, 18)
            .at(hour, minute, second, 0)
            .to_zoned_datetime(TimeZone::fixed(Offset::constant(0)))
            .unwrap(),
    )
}

/// Runs `steps` and returns the probe, how many frames were drawn, and the waits' timeouts.
fn play(clock: &ManualClock, steps: Vec<Step>) -> (Probe, usize, Vec<Duration>) {
    let mut probe = Probe::default();
    let mut events = Scripted::new(clock, steps);
    let mut frames = 0;
    run(&mut probe, &mut events, clock, &mut |_: &Probe| {
        frames += 1;
        Ok(())
    })
    .unwrap();
    (probe, frames, events.timeouts)
}

#[test]
fn draws_at_start_and_after_keys_and_resizes_only() {
    let clock = clock_at(10, 0, 0);
    let (_, frames, _) = play(
        &clock,
        vec![
            Step::Wait,
            Step::Wait,
            Step::Key(Key::Char('l')),
            Step::Resize,
            Step::Wait,
            Step::Key(Key::Char('q')),
        ],
    );
    // Start, plus the first date check (the probe starts without a date), the key, the
    // resize; the quiet waits draw nothing.
    assert_eq!(frames, 4);
}

#[test]
fn keys_carry_the_date_at_the_moment_they_come() {
    let clock = clock_at(23, 59, 30);
    let (probe, _, _) = play(
        &clock,
        vec![
            Step::Key(Key::Char('t')),
            Step::Wait,
            Step::Key(Key::Char('q')),
        ],
    );
    assert_eq!(
        probe.keys[0],
        (Key::Char('t'), jiff::civil::date(2026, 5, 18))
    );
    assert_eq!(
        probe.keys[1],
        (Key::Char('q'), jiff::civil::date(2026, 5, 19))
    );
}

/// "Today" was set once at start-up, so a calendar left open past midnight kept
/// highlighting yesterday.
#[test]
fn midnight_moves_today_and_redraws() {
    let clock = clock_at(23, 59, 30);
    let (probe, frames, timeouts) = play(&clock, vec![Step::Wait, Step::Key(Key::Char('q'))]);
    assert_eq!(timeouts[0], Duration::from_secs(30), "waits until midnight");
    assert_eq!(probe.today, Some(jiff::civil::date(2026, 5, 19)));
    assert_eq!(frames, 2, "start, then the new date");
}

#[test]
fn waits_at_most_a_minute_between_date_checks() {
    let clock = clock_at(10, 0, 0);
    let (_, _, timeouts) = play(&clock, vec![Step::Key(Key::Char('q'))]);
    assert_eq!(timeouts, [MAX_DATE_CHECK_INTERVAL]);
}
