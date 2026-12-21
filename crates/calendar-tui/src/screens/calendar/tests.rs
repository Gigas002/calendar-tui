use calendar_tui_core::date::naive_from_ymd;
use calendar_tui_core::navigation::{Mode, Navigation};

use super::CalendarScreen;
use crate::config::Config;
use crate::settings::Settings;
use crate::theme::Theme;
use crate::ui::input::Key;
use crate::ui::{Flow, Screen};

fn today() -> calendar_tui_core::date::Date {
    naive_from_ymd(2026, 5, 18).unwrap()
}

/// A screen showing May 2026 in `mode`, with the 18th as today: no clock involved.
fn screen_in(mode: Mode) -> CalendarScreen {
    let settings = Settings::resolve(&Config::default(), &Theme::default()).unwrap();
    CalendarScreen::at(settings, Navigation::new(mode, today()))
}

fn press(screen: &mut CalendarScreen, key: Key) -> Flow {
    screen.key(key, today())
}

fn view(screen: &CalendarScreen) -> (Mode, i16, i8, i8) {
    let v = screen.navigation();
    (v.mode, v.view_year, v.view_month, v.focused_month)
}

#[test]
fn starts_at_today_in_the_configured_mode() {
    let config: Config = toml::from_str("[display]\ndefault_mode = \"month\"\n").unwrap();
    let settings = Settings::resolve(&config, &Theme::default()).unwrap();
    let screen = CalendarScreen::new(settings, today());
    assert_eq!(view(&screen), (Mode::Month, 2026, 5, 5));
    assert_eq!((screen.grid().year, screen.grid().month), (2026, 5));
}

#[test]
fn q_and_ctrl_c_quit_from_every_mode() {
    for mode in [Mode::Month, Mode::Year] {
        assert_eq!(press(&mut screen_in(mode), Key::Char('q')), Flow::Quit);
        assert_eq!(press(&mut screen_in(mode), Key::Interrupt), Flow::Quit);
        assert_eq!(
            press(&mut screen_in(mode), Key::Char('c')),
            Flow::Continue,
            "a plain c doesn't quit"
        );
    }
}

#[test]
fn m_y_and_esc_switch_views() {
    let mut screen = screen_in(Mode::Year);
    press(&mut screen, Key::Char('m'));
    assert_eq!(view(&screen).0, Mode::Month);
    press(&mut screen, Key::Esc);
    assert_eq!(view(&screen).0, Mode::Year);
    press(&mut screen, Key::Esc);
    assert_eq!(view(&screen).0, Mode::Year, "Esc in year view stays");
    press(&mut screen, Key::Char('m'));
    press(&mut screen, Key::Char('y'));
    assert_eq!(view(&screen).0, Mode::Year);
}

#[test]
fn year_view_moves_the_focus_and_opens_months() {
    let mut screen = screen_in(Mode::Year);
    press(&mut screen, Key::Char('l'));
    press(&mut screen, Key::Right);
    assert_eq!(view(&screen), (Mode::Year, 2026, 7, 7));
    press(&mut screen, Key::Char('h'));
    assert_eq!(view(&screen), (Mode::Year, 2026, 6, 6));
    press(&mut screen, Key::Char('j'));
    press(&mut screen, Key::PageDown);
    assert_eq!(view(&screen).1, 2028);
    assert_eq!(screen.year_grids()[0].year, 2028, "grids follow the year");
    press(&mut screen, Key::Char('k'));
    press(&mut screen, Key::PageUp);
    assert_eq!(view(&screen).1, 2026);
    press(&mut screen, Key::Enter);
    assert_eq!(view(&screen), (Mode::Month, 2026, 6, 6));
    assert_eq!((screen.grid().year, screen.grid().month), (2026, 6));
}

#[test]
fn month_view_moves_by_month_and_year_and_back_to_today() {
    let mut screen = screen_in(Mode::Month);
    press(&mut screen, Key::Char('l'));
    press(&mut screen, Key::PageDown);
    assert_eq!(view(&screen), (Mode::Month, 2026, 7, 7));
    press(&mut screen, Key::Left);
    press(&mut screen, Key::PageUp);
    press(&mut screen, Key::Char('h'));
    assert_eq!(view(&screen), (Mode::Month, 2026, 4, 4));
    press(&mut screen, Key::Down);
    assert_eq!(view(&screen).1, 2027);
    press(&mut screen, Key::Char('k'));
    assert_eq!(view(&screen).1, 2026);
    assert_eq!(screen.grid().month, 4, "grid follows the view");
    let later = naive_from_ymd(2026, 9, 2).unwrap();
    screen.key(Key::Char('t'), later);
    assert_eq!(
        view(&screen),
        (Mode::Month, 2026, 9, 9),
        "t goes to the date it's given"
    );
    assert_eq!(screen.navigation().today, later);
}

#[test]
fn selection_mode_moves_by_day_and_week() {
    let mut screen = screen_in(Mode::Month);
    press(&mut screen, Key::Char(' '));
    assert!(screen.navigation().selection_mode);
    assert_eq!(
        screen.navigation().selected_day,
        Some(18),
        "starts on today"
    );
    press(&mut screen, Key::Char('l'));
    press(&mut screen, Key::Down);
    assert_eq!(screen.navigation().selected_day, Some(26));
    press(&mut screen, Key::Char('h'));
    press(&mut screen, Key::PageUp);
    press(&mut screen, Key::Char('k'));
    assert_eq!(screen.navigation().selected_day, Some(11));
    press(&mut screen, Key::PageDown);
    press(&mut screen, Key::Char('j'));
    press(&mut screen, Key::Char('j'));
    assert_eq!(
        screen.navigation().selected_day,
        Some(31),
        "clamped to the month"
    );
    assert_eq!(view(&screen).2, 5, "selection doesn't change the month");
    press(&mut screen, Key::Enter);
    assert!(!screen.navigation().selection_mode);
    assert_eq!(screen.navigation().selected_day, None);
}

/// "Today" was set once at start-up, so a calendar left open past midnight kept
/// highlighting yesterday.
#[test]
fn set_today_moves_today_once() {
    let mut screen = screen_in(Mode::Year);
    let tomorrow = today().tomorrow().unwrap();
    assert!(screen.set_today(tomorrow));
    assert_eq!(screen.navigation().today, tomorrow);
    assert!(!screen.set_today(tomorrow), "unchanged date: no redraw");
    assert!(screen.set_today(naive_from_ymd(2030, 1, 1).unwrap()));
}
