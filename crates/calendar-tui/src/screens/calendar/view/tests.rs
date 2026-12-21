use calendar_tui_core::date::naive_from_ymd;
use calendar_tui_core::navigation::{Mode, Navigation};
use calendar_tui_ui::tokens::palette::Palette;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Modifier;

use super::{YearLayout, draw};
use crate::config::Config;
use crate::screens::calendar::CalendarScreen;
use crate::screens::calendar::view_model::build;
use crate::settings::Settings;
use crate::theme::Theme;

const EXAMPLE_CONFIG: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/config.toml"
));

/// The example config's screen on 18 May 2026, in `mode`, after `setup`.
fn screen(mode: Mode, setup: impl FnOnce(&mut Navigation)) -> CalendarScreen {
    let config: Config = toml::from_str(EXAMPLE_CONFIG).unwrap();
    let settings = Settings::resolve(&config, &Theme::default()).unwrap();
    let mut navigation = Navigation::new(mode, naive_from_ymd(2026, 5, 18).unwrap());
    setup(&mut navigation);
    CalendarScreen::at(settings, navigation)
}

fn render(screen: &CalendarScreen, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|f| draw(&build(screen), &Palette::default(), f))
        .unwrap();
    terminal.backend().buffer().clone()
}

fn text(buffer: &Buffer) -> String {
    let area = buffer.area;
    (0..area.height)
        .map(|y| {
            (0..area.width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_month_view_shows_the_week_numbers_column() {
    let screen = screen(Mode::Month, |_| {});
    let shown = text(&render(&screen, 80, 24));
    assert!(shown.contains("Wk"), "{shown}");
    assert!(shown.contains("May 2026"), "{shown}");
    assert!(
        shown.contains(" 18 "),
        "the first ISO week of May 2026\n{shown}"
    );
}

/// Space selects today by default, but today's style took precedence over the selection,
/// so nothing looked selected until the selection moved off today.
#[test]
fn a_selected_today_is_drawn_selected_in_todays_color() {
    let screen = screen(Mode::Month, |n| n.toggle_selection_mode());
    let buffer = render(&screen, 80, 30);
    let selected: String = buffer
        .content()
        .iter()
        .filter(|c| c.modifier.contains(Modifier::REVERSED))
        .map(|c| c.symbol())
        .collect();
    assert_eq!(selected, "18");
    let cell = buffer
        .content()
        .iter()
        .find(|c| c.modifier.contains(Modifier::REVERSED))
        .unwrap();
    assert_eq!(
        cell.fg,
        Palette::default().today.to_color(),
        "today keeps its color"
    );
}

#[test]
fn the_year_view_shows_every_month() {
    let shown = text(&render(&screen(Mode::Year, |_| {}), 120, 40));
    for name in ["Jan", "May", "Dec"] {
        assert!(shown.contains(name), "missing month title {name}\n{shown}");
    }
}

#[test]
fn year_layout_steps_down_with_the_terminal_size() {
    let layout = |w, h, weeks| {
        YearLayout::choose(w, h, weeks)
            .map(|l| (l.per_row, l.full_chrome, l.bordered, l.week_numbers))
    };
    // Roomy: four months a row, everything on.
    assert_eq!(layout(120, 40, true), Some((4, true, true, true)));
    // Shorter: the status and header shrink, then the borders go.
    assert_eq!(layout(120, 30, true), Some((4, false, true, true)));
    assert_eq!(layout(120, 24, true), Some((4, false, false, true)));
    // Narrower: three months a row (taller) rather than squeezed days.
    assert_eq!(layout(100, 40, true), Some((3, false, true, true)));
    assert_eq!(layout(80, 40, true), Some((3, false, true, true)));
    // Week numbers go only when nothing fits with them.
    assert_eq!(layout(96, 24, true), Some((4, false, false, false)));
    assert_eq!(layout(96, 24, false), Some((4, false, false, false)));
    // Too small for any of it.
    assert_eq!(layout(80, 24, true), None);
    assert_eq!(layout(120, 22, false), None);
}

/// Every day of every month must be drawn, and readable: mini months below 33 lines were
/// empty boxes, and below ~110 columns days ran together ("28293031") or into the week
/// number ("526 27").
#[test]
fn every_month_shows_readable_days_wherever_the_year_view_fits() {
    let screen = screen(Mode::Year, |_| {});
    for (width, height) in [
        (120, 23),
        (120, 26),
        (120, 33),
        (100, 40),
        (80, 34),
        (160, 50),
    ] {
        let shown = text(&render(&screen, width, height));
        for month in ["Jan", "Jun", "Dec"] {
            assert!(
                shown.contains(month),
                "{width}x{height}: no {month}\n{shown}"
            );
        }
        // The 31st appears in the seven 31-day months of 2026 (and as padding).
        assert!(
            shown.matches(" 31").count() >= 7,
            "{width}x{height}: days missing\n{shown}"
        );
        // No two day numbers (or a week number and a day) touch.
        for run in ["2829", "2930", "3031", "1011", "1112", "526"] {
            assert!(!shown.contains(run), "{width}x{height}: {run:?}\n{shown}");
        }
    }
}

#[test]
fn too_small_for_the_year_view_says_so() {
    let shown = text(&render(&screen(Mode::Year, |_| {}), 80, 24));
    assert!(shown.contains("needs at least"), "{shown}");
    assert!(shown.contains("m: month view"), "{shown}");
}
