//! A month in the year view: its name and its weeks, small, in a panel that takes the
//! selected color when the month has the focus.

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

/// The months' short names, January first.
pub const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// What a mini month shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The month's short name.
    pub title: &'static str,
    /// Whether it has the focus.
    pub focused: bool,
    /// The weeks; nothing is selected in the year view.
    pub grid: DayGrid,
}

/// `grid`, month `month` of the year, as `navigation` sees it.
pub fn props(month: i8, grid: &MonthGrid, navigation: &Navigation) -> Props {
    Props {
        title: MONTH_NAMES[(month - 1) as usize],
        focused: navigation.focused_month == month,
        grid: super::day_grid(grid, navigation.today, None),
    }
}

/// Draws the month in `area`: in a bordered panel when `bordered`, else an open one; with
/// the week numbers when `week_numbers`. Nothing below 4x4.
pub fn render(
    props: &Props,
    bordered: bool,
    week_numbers: bool,
    palette: &Palette,
    area: Rect,
    buf: &mut Buffer,
) {
    if area.width < 4 || area.height < 4 {
        return;
    }
    let panel = Panel {
        title: Some(props.title),
        focused: props.focused,
    };
    let inner = if bordered {
        let block = panel.block(palette);
        let inner = block.inner(area);
        block.render(area, buf);
        inner
    } else {
        // No border to color: the focused month's title is reversed instead. A column on
        // each side keeps neighbouring months' days apart.
        panel.render_open(palette, area, buf)
    };
    props
        .grid
        .render(Size::Small, week_numbers, palette, inner, buf);
}
