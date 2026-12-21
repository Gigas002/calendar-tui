//! The calendar's widgets: each turns calendar values into a design-system piece's plain
//! props (`props`) and draws them (`render`).

pub mod mini_month;
pub mod month_grid;

use calendar_tui_core::date::{Date, Weekday};
use calendar_tui_core::grid::{DayCell, MonthGrid};
use calendar_tui_ui::atoms::day::{Day, Look};
use calendar_tui_ui::molecules::day_grid::{DayGrid, Week};

/// `grid` as the design system's day grid: today is `today`, and the day `selected` (of
/// the grid's month) is selected.
fn day_grid(grid: &MonthGrid, today: Date, selected: Option<i8>) -> DayGrid {
    let look = |cell: &DayCell| Look {
        today: cell.date == today,
        in_month: cell.in_month,
        selected: cell.in_month && selected == Some(cell.day),
        weekend: matches!(cell.date.weekday(), Weekday::Saturday | Weekday::Sunday),
    };
    DayGrid {
        weeks: grid
            .weeks
            .iter()
            .zip(grid.iso_week_numbers())
            .map(|(week, number)| Week {
                number,
                days: week.each_ref().map(|cell| Day {
                    number: cell.day,
                    look: look(cell),
                }),
            })
            .collect(),
    }
}
