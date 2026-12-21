//! The calendar screen as plain values, read from its state; drawn by [`super::view`].

use calendar_tui_core::date::{WeekStart, naive_from_ymd};
use calendar_tui_core::navigation::Mode;

use super::CalendarScreen;
use crate::widgets::mini_month::{self, MONTH_NAMES};
use crate::widgets::month_grid;

#[cfg(test)]
mod tests;

const WEEKDAY_LABELS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
const HELP_MONTH_NAV: &str = "h/l month  j/k year  esc year-view  t today  space select  q quit";
const HELP_MONTH_SELECT: &str = "h/l day  k/j week  esc year-view  space exit  t today  q quit";
const HELP_YEAR: &str = "h/l month  j/k year  enter month-view  t today  q quit";

/// What the screen shows: a month, or a year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarVm {
    /// The month view.
    Month(MonthVm),
    /// The year view.
    Year(YearVm),
}

/// The month view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthVm {
    /// Today, and how many weeks the month spans.
    pub status: String,
    /// The month and year.
    pub header: String,
    /// The weekdays' names, from the week's first day.
    pub weekdays: [&'static str; 7],
    /// Whether to show the week numbers.
    pub week_numbers: bool,
    /// The grid.
    pub grid: month_grid::Props,
    /// What the keys do.
    pub help: &'static str,
}

/// The year view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearVm {
    /// Today, and the year.
    pub status: String,
    /// The year and the focused month.
    pub header: String,
    /// The status and the header on one line, for small terminals.
    pub status_line: String,
    /// Whether to show the week numbers (where there is room).
    pub week_numbers: bool,
    /// The twelve months, January first.
    pub months: Vec<mini_month::Props>,
    /// What the keys do.
    pub help: &'static str,
}

/// The screen's view of `screen`.
pub fn build(screen: &CalendarScreen) -> CalendarVm {
    let settings = screen.settings();
    let nav = screen.navigation();
    let today = nav.today.strftime(&settings.date_format).to_string();
    match nav.mode {
        Mode::Month => CalendarVm::Month(MonthVm {
            status: format!("{today}    Weeks: {}", screen.grid().week_count()),
            header: naive_from_ymd(nav.view_year, nav.view_month, 1)
                .map(|d| d.strftime(&settings.month_year_format).to_string())
                .unwrap_or_else(|| format!("{} / {}", nav.view_month, nav.view_year)),
            weekdays: weekday_labels(settings.week_start),
            week_numbers: settings.show_week_numbers,
            grid: month_grid::props(screen.grid(), nav),
            help: if nav.selection_mode {
                HELP_MONTH_SELECT
            } else {
                HELP_MONTH_NAV
            },
        }),
        Mode::Year => {
            let status = format!("{today}    Year: {}", nav.view_year);
            let focused = MONTH_NAMES[(nav.focused_month - 1) as usize];
            CalendarVm::Year(YearVm {
                header: format!("{} — {focused}", nav.view_year),
                status_line: format!(" {status} — {focused}"),
                status,
                week_numbers: settings.show_week_numbers,
                months: screen
                    .year_grids()
                    .iter()
                    .zip(1..)
                    .map(|(grid, month)| mini_month::props(month, grid, nav))
                    .collect(),
                help: HELP_YEAR,
            })
        }
    }
}

/// The weekdays' names, from `week_start`.
pub fn weekday_labels(week_start: WeekStart) -> [&'static str; 7] {
    let offset = week_start.days_from_monday() as usize;
    std::array::from_fn(|i| WEEKDAY_LABELS[(i + offset) % 7])
}
