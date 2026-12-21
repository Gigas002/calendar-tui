use calendar_tui_core::clock::ManualClock;
use calendar_tui_core::navigation::Mode;
use jiff::tz::{Offset, TimeZone};

use super::screen;
use crate::config::Config;
use crate::settings::Settings;
use crate::theme::Theme;

#[test]
fn starts_on_the_clocks_date_in_the_configured_mode() {
    let clock = ManualClock::new(
        jiff::civil::date(2031, 2, 3)
            .at(9, 0, 0, 0)
            .to_zoned_datetime(TimeZone::fixed(Offset::constant(0)))
            .unwrap(),
    );
    let settings = Settings::resolve(&Config::default(), &Theme::default()).unwrap();
    let screen = screen(settings, &clock);
    let nav = screen.navigation();
    assert_eq!(
        (nav.mode, nav.view_year, nav.view_month),
        (Mode::Year, 2031, 2)
    );
    assert_eq!(nav.today, jiff::civil::date(2031, 2, 3));
}
