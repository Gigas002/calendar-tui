use calendar_tui_core::date::{WeekStart, naive_from_ymd};
use calendar_tui_core::grid::MonthGrid;
use calendar_tui_core::navigation::{Mode, Navigation};
use calendar_tui_ui::tokens::palette::Palette;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::{props, render};

fn june(focused_month: i8) -> super::Props {
    let mut navigation = Navigation::new(Mode::Year, naive_from_ymd(2026, 5, 18).unwrap());
    navigation.focused_month = focused_month;
    props(
        6,
        &MonthGrid::build(2026, 6, WeekStart::Monday),
        &navigation,
    )
}

fn lines(bordered: bool, width: u16, height: u16) -> Vec<String> {
    let mut buf = Buffer::empty(Rect::new(0, 0, width, height));
    render(
        &june(6),
        bordered,
        false,
        &Palette::default(),
        buf.area,
        &mut buf,
    );
    (0..height)
        .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

#[test]
fn named_and_focused_by_month() {
    assert_eq!(june(6).title, "Jun");
    assert!(june(6).focused);
    assert!(!june(5).focused);
}

#[test]
fn nothing_is_selected_and_today_shows_where_it_falls() {
    let p = june(6);
    let days: Vec<_> = p.grid.weeks.iter().flat_map(|w| w.days).collect();
    assert!(days.iter().all(|d| !d.look.selected));
    assert!(days.iter().all(|d| !d.look.today), "today is in May");
}

#[test]
fn bordered_or_open() {
    let bordered = lines(true, 23, 8);
    assert!(bordered[0].starts_with("┌ Jun "));
    assert!(bordered[1].contains('1'));
    let open = lines(false, 23, 7);
    assert_eq!(open[0].trim(), "Jun");
    assert!(open[1].contains('1'));
}

#[test]
fn too_small_draws_nothing() {
    assert!(lines(true, 3, 8).iter().all(|l| l.trim().is_empty()));
}
