//! The month view's grid: the month's weeks in a bordered panel, large.

use calendar_tui_core::grid::MonthGrid;
use calendar_tui_core::navigation::Navigation;
use calendar_tui_ui::molecules::day_grid::{DayGrid, Size};
use calendar_tui_ui::molecules::panel::Panel;
use calendar_tui_ui::tokens::palette::Palette;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

#[cfg(test)]
mod tests;

/// What the grid shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The weeks.
    pub grid: DayGrid,
}

/// The grid of `grid`, as `navigation` sees it: its today and, in selection mode, its
/// selected day.
pub fn props(grid: &MonthGrid, navigation: &Navigation) -> Props {
    let selected = navigation
        .selection_mode
        .then_some(navigation.selected_day)
        .flatten();
    Props {
        grid: super::day_grid(grid, navigation.today, selected),
    }
}

/// Draws the grid in `area`, with the week numbers when `week_numbers`.
pub fn render(props: &Props, week_numbers: bool, palette: &Palette, area: Rect, buf: &mut Buffer) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let block = Panel::default().block(palette);
    let inner = block.inner(area);
    block.render(area, buf);
    props
        .grid
        .render(Size::Large, week_numbers, palette, inner, buf);
}
