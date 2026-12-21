use calendar_tui_core::date::{WeekStart, naive_from_ymd};
use calendar_tui_core::grid::MonthGrid;
use calendar_tui_core::navigation::{Mode, Navigation};
use calendar_tui_ui::tokens::palette::Palette;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use super::{props, render};

fn may_2026(selected: Option<i8>) -> super::Props {
    let mut navigation = Navigation::new(Mode::Month, naive_from_ymd(2026, 5, 18).unwrap());
    navigation.selection_mode = selected.is_some();
    navigation.selected_day = selected;
    props(&MonthGrid::build(2026, 5, WeekStart::Monday), &navigation)
}

#[test]
fn today_is_today_by_date_not_by_number() {
    let grid = may_2026(None).grid;
    let todays: Vec<_> = grid
        .weeks
        .iter()
        .flat_map(|w| w.days)
        .filter(|d| d.look.today)
        .map(|d| d.number)
        .collect();
    assert_eq!(todays, [18]);
}

#[test]
fn only_the_months_own_day_is_selected() {
    // May 2026's grid ends on Sunday the 31st; nothing of June pads it, but April's 27th
    // to 30th pad its first week.
    let grid = may_2026(Some(28)).grid;
    let selected: Vec<_> = grid
        .weeks
        .iter()
        .flat_map(|w| w.days)
        .filter(|d| d.look.selected)
        .map(|d| (d.number, d.look.in_month))
        .collect();
    assert_eq!(selected, [(28, true)]);
    assert!(
        may_2026(None)
            .grid
            .weeks
            .iter()
            .flat_map(|w| w.days)
            .all(|d| !d.look.selected)
    );
}

#[test]
fn draws_a_bordered_grid_with_week_numbers() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 40, 12));
    render(
        &may_2026(None),
        true,
        &Palette::default(),
        buf.area,
        &mut buf,
    );
    let text: String = buf.content().iter().map(|c| c.symbol()).collect();
    assert!(text.starts_with('┌'));
    assert!(text.contains("18"), "the first ISO week of May 2026");
    let underlined: String = buf
        .content()
        .iter()
        .filter(|c| c.modifier.contains(Modifier::UNDERLINED))
        .map(|c| c.symbol())
        .collect();
    assert_eq!(underlined, "18", "today's digits only are underlined");
}
