//! Moving through the calendar: which year and month are shown, which month is focused in
//! the year, which day is selected in the month. "Today" is always given: nothing here
//! reads the clock.

use crate::date::{Date, MAX_YEAR, MIN_YEAR, days_in_month, naive_from_ymd};

/// How the calendar is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// One month, its days large.
    Month,
    /// The twelve months of a year.
    #[default]
    Year,
}

/// Where the user is in the calendar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Navigation {
    /// Month or year.
    pub mode: Mode,
    /// The year shown.
    pub view_year: i16,
    /// The month shown in month mode (1–12).
    pub view_month: i8,
    /// Month highlighted in year view (1–12); kept in sync with `view_month` when navigating.
    pub focused_month: i8,
    /// The day picked in selection mode.
    pub selected_day: Option<i8>,
    /// Whether keys move a selected day (month mode) instead of the month.
    pub selection_mode: bool,
    /// Today's date, as last given.
    pub today: Date,
}

impl Navigation {
    /// Starts in `mode` at `today`'s month, nothing selected.
    pub fn new(mode: Mode, today: Date) -> Self {
        let month = today.month();
        Self {
            mode,
            view_year: today.year(),
            view_month: month,
            focused_month: month,
            selected_day: None,
            selection_mode: false,
            today,
        }
    }

    /// Switches to `mode`, dropping any selection; the focused month and the shown month
    /// follow each other.
    pub fn set_mode(&mut self, mode: Mode) {
        if self.mode == mode {
            return;
        }
        self.selection_mode = false;
        self.selected_day = None;
        self.mode = mode;
        match mode {
            Mode::Month => {
                self.view_month = self.focused_month;
            }
            Mode::Year => {
                self.focused_month = self.view_month;
            }
        }
    }

    /// Opens the focused month.
    pub fn enter_month_mode(&mut self) {
        self.view_month = self.focused_month;
        self.set_mode(Mode::Month);
    }

    /// Focuses the month before (not past January).
    pub fn focus_prev_month(&mut self) {
        self.focused_month = self.focused_month.saturating_sub(1).max(1);
        self.view_month = self.focused_month;
    }

    /// Focuses the month after (not past December).
    pub fn focus_next_month(&mut self) {
        self.focused_month = (self.focused_month + 1).min(12);
        self.view_month = self.focused_month;
    }

    /// Keeps the selected day inside the shown month.
    pub fn clamp_selected_day(&mut self) {
        let max = days_in_month(self.view_year, self.view_month);
        if let Some(day) = self.selected_day {
            if day > max {
                self.selected_day = Some(max);
            } else if day == 0 {
                self.selected_day = Some(1);
            }
        }
    }

    /// Starts selecting (today, or the 1st) or stops; month mode only.
    pub fn toggle_selection_mode(&mut self) {
        if self.mode != Mode::Month {
            return;
        }
        if self.selection_mode {
            self.selection_mode = false;
            self.selected_day = None;
            return;
        }
        self.selection_mode = true;
        self.selected_day = Some(self.default_select_day());
    }

    /// Selects the day before, within the month.
    pub fn select_prev_day(&mut self) {
        let Some(day) = self.selected_day else {
            return;
        };
        self.selected_day = Some(day.saturating_sub(1).max(1));
    }

    /// Selects the day after, within the month.
    pub fn select_next_day(&mut self) {
        let Some(day) = self.selected_day else {
            return;
        };
        let max = days_in_month(self.view_year, self.view_month);
        self.selected_day = Some((day + 1).min(max));
    }

    /// Selects the same weekday a week earlier, within the month.
    pub fn select_prev_week(&mut self) {
        self.shift_selected_day(-7);
    }

    /// Selects the same weekday a week later, within the month.
    pub fn select_next_week(&mut self) {
        self.shift_selected_day(7);
    }

    /// Shows the month before.
    pub fn prev_month(&mut self) {
        self.shift_month(-1);
        self.focused_month = self.view_month;
    }

    /// Shows the month after.
    pub fn next_month(&mut self) {
        self.shift_month(1);
        self.focused_month = self.view_month;
    }

    /// Shows the year before (not before [`MIN_YEAR`]).
    pub fn prev_year(&mut self) {
        self.view_year = (self.view_year - 1).max(MIN_YEAR);
        self.clamp_selected_day();
    }

    /// Shows the year after (not after [`MAX_YEAR`]).
    pub fn next_year(&mut self) {
        self.view_year = (self.view_year + 1).min(MAX_YEAR);
        self.clamp_selected_day();
    }

    /// Moves to `today`'s month (and day, when selecting), which becomes today.
    pub fn jump_to_today(&mut self, today: Date) {
        self.today = today;
        self.view_year = self.today.year();
        self.view_month = self.today.month();
        self.focused_month = self.today.month();
        if self.selection_mode && self.mode == Mode::Month {
            self.selected_day = Some(self.today.day());
        } else {
            self.selected_day = None;
        }
        self.clamp_selected_day();
    }

    fn default_select_day(&self) -> i8 {
        if self.view_year == self.today.year() && self.view_month == self.today.month() {
            self.today.day()
        } else {
            1
        }
    }

    fn shift_selected_day(&mut self, delta: i8) {
        let Some(day) = self.selected_day else {
            return;
        };
        let max = days_in_month(self.view_year, self.view_month);
        self.selected_day = Some(day.saturating_add(delta).clamp(1, max));
    }

    fn shift_month(&mut self, delta: i8) {
        let Some(first) = naive_from_ymd(self.view_year, self.view_month, 1) else {
            return;
        };
        let Ok(next) = first.checked_add(jiff::Span::new().months(delta)) else {
            return;
        };
        if !(MIN_YEAR..=MAX_YEAR).contains(&next.year()) {
            return;
        }
        self.view_year = next.year();
        self.view_month = next.month();
        self.clamp_selected_day();
    }
}

#[cfg(test)]
mod tests;
