use calendar_tui_core::date::{WeekStart, naive_from_ymd};
use calendar_tui_core::navigation::{Mode, Navigation};

use super::{CalendarVm, build, weekday_labels};
use crate::config::Config;
use crate::screens::calendar::CalendarScreen;
use crate::settings::Settings;
use crate::theme::Theme;

fn screen(mode: Mode, config: &str) -> CalendarScreen {
    let config: Config = toml::from_str(config).unwrap();
    let settings = Settings::resolve(&config, &Theme::default()).unwrap();
    CalendarScreen::at(
        settings,
        Navigation::new(mode, naive_from_ymd(2026, 5, 18).unwrap()),
    )
}

#[test]
fn weekday_labels_rotate_with_week_start() {
    assert_eq!(weekday_labels(WeekStart::Monday)[0], "Mo");
    assert_eq!(weekday_labels(WeekStart::Sunday)[0], "Su");
    assert_eq!(weekday_labels(WeekStart::Sunday)[1], "Mo");
}

#[test]
fn the_month_view_says_today_the_month_and_its_weeks() {
    let CalendarVm::Month(vm) = build(&screen(Mode::Month, "")) else {
        panic!("month mode")
    };
    assert_eq!(vm.status, "Mon, 18 May 2026    Weeks: 5");
    assert_eq!(vm.header, "May 2026");
    assert_eq!(vm.grid.grid.weeks.len(), 5);
    assert!(vm.help.contains("space select"));
}

#[test]
fn the_year_view_names_the_year_and_the_focused_month() {
    let CalendarVm::Year(vm) = build(&screen(
        Mode::Year,
        "[calendar]\nshow_week_numbers = true\n",
    )) else {
        panic!("year mode")
    };
    assert_eq!(vm.status, "Mon, 18 May 2026    Year: 2026");
    assert_eq!(vm.header, "2026 — May");
    assert_eq!(vm.status_line, " Mon, 18 May 2026    Year: 2026 — May");
    assert!(vm.week_numbers);
    assert_eq!(vm.months.len(), 12);
    assert!(vm.months[4].focused);
    assert_eq!(vm.months[11].title, "Dec");
}

/// chrono panicked mid-draw on a directive it didn't know ("%Q"); jiff prints the directive
/// as written, so a typo in the config shows up on screen instead of crashing.
#[test]
fn unknown_format_directives_come_out_as_written() {
    let config = "[display]\ndate_format = \"%Q %d\"\nmonth_year_format = \"%B %E\"\n";
    let CalendarVm::Month(vm) = build(&screen(Mode::Month, config)) else {
        panic!("month mode")
    };
    assert!(vm.status.starts_with("%Q 18"), "{}", vm.status);
    assert_eq!(vm.header, "May %E");
}
