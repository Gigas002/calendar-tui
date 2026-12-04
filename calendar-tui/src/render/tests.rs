use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Modifier;

use ratatui::layout::Rect;

use super::{column_rects, day_line, draw, row_rects, style_for_cell, weekday_labels};
use crate::settings::Settings;
use crate::theme::Theme;
use libcalendar_tui::date::{Date, WeekStart, naive_from_ymd};
use libcalendar_tui::grid::MAX_WEEK_ROWS;
use libcalendar_tui::grid::{DayCell, MonthGrid, build_year_grids};
use libcalendar_tui::navigation::{Mode, Navigation};

fn example_settings_for_view(year: i16, month: i8, today: Date) -> Settings {
    let config: crate::config::Config = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/config.toml"
    )))
    .unwrap();
    let theme: Theme = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/theme.toml"
    )))
    .unwrap();
    let mut settings = Settings::resolve(&config, &theme).unwrap();
    settings.view.view_year = year;
    settings.view.view_month = month;
    settings.view.today = today;
    settings.view.mode = Mode::Month;
    settings.view.focused_month = month;
    settings.view.selected_day = None;
    settings.view.selection_mode = false;
    settings.grid = MonthGrid::build(year, month, settings.week_start);
    settings
}

fn view_state(
    year: i16,
    month: i8,
    today: Date,
    selected_day: Option<i8>,
    selection_mode: bool,
) -> Navigation {
    Navigation {
        mode: Mode::Month,
        view_year: year,
        view_month: month,
        focused_month: month,
        selected_day,
        selection_mode,
        today,
    }
}

#[test]
fn column_rects_splits_width_evenly() {
    let area = Rect::new(0, 0, 20, 1);
    let cols = column_rects(area, 7);
    assert_eq!(cols.len(), 7);
    let total: u16 = cols.iter().map(|r| r.width).sum();
    assert_eq!(total, area.width);
    let min = cols.iter().map(|r| r.width).min().unwrap();
    let max = cols.iter().map(|r| r.width).max().unwrap();
    assert!(max - min <= 1, "column widths should differ by at most 1");
    assert_eq!(
        cols.last().unwrap().x + cols.last().unwrap().width,
        area.right()
    );
}

#[test]
fn year_mini_week_rows_use_uniform_height_with_bottom_remainder() {
    let inner_height = 11u16;
    let slots = MAX_WEEK_ROWS as u16;
    let row_height = inner_height / slots;
    assert_eq!(row_height, 1);
    assert_eq!(row_height * slots, 6);
    assert_eq!(inner_height - row_height * slots, 5);
}

#[test]
fn row_rects_splits_height_evenly() {
    let area = Rect::new(0, 0, 1, 11);
    let rows = row_rects(area, 6);
    assert_eq!(rows.len(), 6);
    let total: u16 = rows.iter().map(|r| r.height).sum();
    assert_eq!(total, area.height);
    let min = rows.iter().map(|r| r.height).min().unwrap();
    let max = rows.iter().map(|r| r.height).max().unwrap();
    assert!(max - min <= 1);
    assert_eq!(
        rows.last().unwrap().y + rows.last().unwrap().height,
        area.bottom()
    );
}

#[test]
fn weekday_labels_rotate_with_week_start() {
    assert_eq!(weekday_labels(WeekStart::Monday)[0], "Mo");
    assert_eq!(weekday_labels(WeekStart::Sunday)[0], "Su");
}

#[test]
fn style_for_cell_highlights_today_in_adjacent_month() {
    let theme: Theme = Theme::default();
    let colors = theme.resolve().unwrap();
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let view = view_state(2026, 6, today, None, false);
    let cell = DayCell {
        date: today,
        day: 18,
        in_month: false,
    };
    let style = style_for_cell(&cell, &view, &colors);
    assert!(style.add_modifier.contains(Modifier::BOLD));
    assert_eq!(style.fg, Some(colors.today.to_color()));
}

#[test]
fn style_for_cell_uses_weekend_on_saturday() {
    let theme: Theme = Theme::default();
    let colors = theme.resolve().unwrap();
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let view = view_state(2026, 5, today, None, false);
    let saturday = DayCell {
        date: naive_from_ymd(2026, 5, 16).unwrap(),
        day: 16,
        in_month: true,
    };
    let style = style_for_cell(&saturday, &view, &colors);
    assert_eq!(style.fg, Some(colors.weekend.to_color()));
}

#[test]
fn style_for_cell_uses_other_month_when_not_today() {
    let theme: Theme = Theme::default();
    let colors = theme.resolve().unwrap();
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let view = view_state(2026, 5, today, None, false);
    let cell = DayCell {
        date: naive_from_ymd(2026, 4, 30).unwrap(),
        day: 30,
        in_month: false,
    };
    let style = style_for_cell(&cell, &view, &colors);
    assert_eq!(style.fg, Some(colors.other_month.to_color()));
}

#[test]
fn split_week_column_reserves_fixed_width() {
    let area = Rect::new(0, 0, 40, 1);
    let columns = super::split_week_column(area, true, 4);
    let week_col = columns.week_col.expect("week column");
    assert_eq!(week_col.width, 4);
    assert_eq!(columns.days.width, 36);
    assert_eq!(columns.days.x, 4);
}

#[test]
fn draw_month_with_week_numbers_shows_header_and_iso_weeks() {
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let mut settings = example_settings_for_view(2026, 5, today);
    settings.show_week_numbers = true;

    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| draw(f, &settings))
        .expect("draw should succeed");
    let content: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(content.contains("Wk"));
    let first_week = settings.grid.iso_week_numbers()[0];
    assert!(
        content.contains(&first_week.to_string()),
        "expected ISO week {first_week} in output"
    );
}

#[test]
fn draw_renders_today_digit_in_view_month() {
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let settings = example_settings_for_view(2026, 5, today);
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| draw(f, &settings))
        .expect("draw should succeed");
    let buf = terminal.backend().buffer();
    let content: String = buf.content().iter().map(|c| c.symbol()).collect();
    assert!(content.contains('1'));
    assert!(content.contains('8'));
}

#[test]
fn today_underline_only_on_day_digits() {
    let theme: Theme = Theme::default();
    let colors = theme.resolve().unwrap();
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let view = view_state(2026, 5, today, Some(18), true);
    let cell = DayCell {
        date: today,
        day: 18,
        in_month: true,
    };
    let line = day_line(&cell, &view, &colors, 5);
    let spans: Vec<_> = line.iter().collect();
    assert_eq!(spans.len(), 2);
    assert!(!spans[0].style.add_modifier.contains(Modifier::UNDERLINED));
    assert!(spans[1].style.add_modifier.contains(Modifier::UNDERLINED));
    assert_eq!(spans[1].content, "18");
}

#[test]
fn today_style_requires_matching_date_not_day_number() {
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let settings = example_settings_for_view(2026, 6, today);
    let june_18 = DayCell {
        date: naive_from_ymd(2026, 6, 18).unwrap(),
        day: 18,
        in_month: true,
    };
    let style = style_for_cell(&june_18, &settings.view, &settings.colors);
    assert_ne!(style.fg, Some(settings.colors.today.to_color()));

    let may_18 = DayCell {
        date: today,
        day: 18,
        in_month: true,
    };
    let style = style_for_cell(&may_18, &settings.view, &settings.colors);
    assert_eq!(style.fg, Some(settings.colors.today.to_color()));
}

#[test]
fn selected_style_only_for_in_month_cells() {
    let theme: Theme = Theme::default();
    let colors = theme.resolve().unwrap();
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let view = view_state(2026, 5, today, Some(30), true);
    let trailing = DayCell {
        date: naive_from_ymd(2026, 6, 1).unwrap(),
        day: 1,
        in_month: false,
    };
    let style = style_for_cell(&trailing, &view, &colors);
    assert!(
        !style
            .add_modifier
            .contains(ratatui::style::Modifier::REVERSED)
    );
}

#[test]
fn draw_year_renders_all_month_titles() {
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let mut settings = example_settings_for_view(2026, 5, today);
    settings.view.mode = Mode::Year;
    settings.view.focused_month = 5;
    settings.year_grids = build_year_grids(2026, settings.week_start);

    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| draw(f, &settings))
        .expect("draw should succeed");
    let content: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect();
    for name in ["Jan", "Dec"] {
        assert!(content.contains(name), "missing month title {name}");
    }
}

/// chrono panicked mid-draw on a directive it didn't know ("%Q"); jiff prints the directive
/// as written, so a typo in the config shows up on screen instead of crashing.
#[test]
fn unknown_format_directives_render_as_written() {
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let mut settings = example_settings_for_view(2026, 5, today);
    settings.date_format = "%Q %d".to_string();
    settings.month_year_format = "%B %E".to_string();
    for mode in [Mode::Month, Mode::Year] {
        settings.view.mode = mode;
        let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
        terminal.draw(|f| draw(f, &settings)).unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(text.contains("%Q 18"), "{mode:?}: status line missing");
        if mode == Mode::Month {
            assert!(text.contains("May %E"), "header missing");
        }
    }
}

/// Space selects today by default, but today's style took precedence over the selection, so
/// nothing looked selected until the selection moved off today.
#[test]
fn selected_today_is_drawn_as_selected() {
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let mut settings = example_settings_for_view(2026, 5, today);
    settings.view.selection_mode = true;
    settings.view.selected_day = Some(18);
    let mut terminal = Terminal::new(TestBackend::new(80, 30)).unwrap();
    terminal.draw(|f| draw(f, &settings)).unwrap();
    let buffer = terminal.backend().buffer();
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
        settings.colors.today.to_color(),
        "today keeps its color"
    );
}

fn year_screen(width: u16, height: u16) -> String {
    let today = naive_from_ymd(2026, 5, 18).unwrap();
    let mut settings = example_settings_for_view(2026, 5, today);
    settings.view.mode = Mode::Year;
    settings.year_grids = build_year_grids(2026, settings.week_start);
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|f| draw(f, &settings)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn year_layout_steps_down_with_the_terminal_size() {
    use super::year::YearLayout;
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

/// Every day of every month must be drawn, and readable: in the base, mini months below 33
/// lines were empty boxes, and below ~110 columns days ran together ("28293031") or into the
/// week number ("526 27").
#[test]
fn every_month_shows_readable_days_wherever_the_year_view_fits() {
    for (width, height) in [
        (120, 23),
        (120, 26),
        (120, 33),
        (100, 40),
        (80, 34),
        (160, 50),
    ] {
        let screen = year_screen(width, height);
        for month in ["Jan", "Jun", "Dec"] {
            assert!(
                screen.contains(month),
                "{width}x{height}: no {month}\n{screen}"
            );
        }
        // The 31st appears in the seven 31-day months of 2026 (and as padding).
        let thirty_firsts = screen.matches(" 31").count();
        assert!(
            thirty_firsts >= 7,
            "{width}x{height}: days missing\n{screen}"
        );
        // No two day numbers (or a week number and a day) touch.
        for run in ["2829", "2930", "3031", "1011", "1112", "526"] {
            assert!(!screen.contains(run), "{width}x{height}: {run:?}\n{screen}");
        }
    }
}

#[test]
fn too_small_for_the_year_view_says_so() {
    let screen = year_screen(80, 24);
    assert!(screen.contains("needs at least"), "{screen}");
    assert!(screen.contains("m: month view"), "{screen}");
}
