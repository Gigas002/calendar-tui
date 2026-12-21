//! The calendar screen: a month, or the twelve months of a year, and the keys that move
//! through them.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Today ──────────────────────────┐   ┌ Today ────────────────────────────────┐
//! │Mon, 18 May 2026    Weeks: 5     │   │Mon, 18 May 2026    Year: 2026         │
//! └─────────────────────────────────┘   └───────────────────────────────────────┘
//! ┌─────────────────────────────────┐   ┌───────────────────────────────────────┐
//! │            May 2026             │   │              2026 — May               │
//! └─────────────────────────────────┘   └───────────────────────────────────────┘
//!  Wk  Mo  Tu  We  Th  Fr  Sa  Su       ┌ Jan ──────┐┌ Feb ──────┐ ... (4, 3 or 2
//! ┌─────────────────────────────────┐   │ 1  1  2  3 ││ 5        1│      months a row,
//! │ 18       1   2   3   4   5   6  │   │ ...        ││ ...       │      as the terminal
//! │ ...                             │   └────────────┘└───────────┘      allows)
//! └─────────────────────────────────┘
//!   h/l month  j/k year  ...  q quit     h/l month  j/k year  enter month-view  ...
//! ```

use calendar_tui_core::date::Date;
use calendar_tui_core::grid::{MonthGrid, build_year_grids};
use calendar_tui_core::navigation::{Mode, Navigation};
use ratatui::Frame;

use crate::settings::Settings;
use crate::ui::input::Key;
use crate::ui::{Flow, Screen};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// The calendar screen's state: where the user is, and the grids that shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarScreen {
    settings: Settings,
    navigation: Navigation,
    grid: MonthGrid,
    year_grids: Vec<MonthGrid>,
}

impl CalendarScreen {
    /// The screen at `today`, in the configured mode.
    pub fn new(settings: Settings, today: Date) -> Self {
        let navigation = Navigation::new(settings.default_mode, today);
        Self::at(settings, navigation)
    }

    /// The screen at `navigation`.
    pub fn at(settings: Settings, navigation: Navigation) -> Self {
        let grid = MonthGrid::build(
            navigation.view_year,
            navigation.view_month,
            settings.week_start,
        );
        let year_grids = build_year_grids(navigation.view_year, settings.week_start);
        let mut screen = Self {
            settings,
            navigation,
            grid,
            year_grids,
        };
        screen.sync();
        screen
    }

    /// What it runs with.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Where the user is.
    pub fn navigation(&self) -> &Navigation {
        &self.navigation
    }

    /// The shown month's grid.
    pub fn grid(&self) -> &MonthGrid {
        &self.grid
    }

    /// The shown year's twelve grids (kept up to date in year mode).
    pub fn year_grids(&self) -> &[MonthGrid] {
        &self.year_grids
    }

    /// Draws the screen: its view model, built now, through its view.
    pub fn draw(&self, frame: &mut Frame) {
        view::draw(&view_model::build(self), &self.settings.palette, frame);
    }

    /// Rebuilds the grids after the navigation moved.
    fn sync(&mut self) {
        self.navigation.clamp_selected_day();
        self.grid = MonthGrid::build(
            self.navigation.view_year,
            self.navigation.view_month,
            self.settings.week_start,
        );
        if self.navigation.mode == Mode::Year {
            self.year_grids = build_year_grids(self.navigation.view_year, self.settings.week_start);
        }
    }

    /// Moves with `f`, then rebuilds the grids.
    fn moved(&mut self, f: impl FnOnce(&mut Navigation)) {
        f(&mut self.navigation);
        self.sync();
    }

    fn set_mode(&mut self, mode: Mode) {
        if self.navigation.mode == mode {
            return;
        }
        match mode {
            Mode::Month => self.moved(Navigation::enter_month_mode),
            Mode::Year => self.moved(|n| n.set_mode(Mode::Year)),
        }
    }

    fn month_key(&mut self, key: Key, today: Date) {
        match key {
            Key::Left | Key::Char('h') | Key::PageUp => self.moved(Navigation::prev_month),
            Key::Right | Key::Char('l') | Key::PageDown => self.moved(Navigation::next_month),
            Key::Up | Key::Char('k') => self.moved(Navigation::prev_year),
            Key::Down | Key::Char('j') => self.moved(Navigation::next_year),
            Key::Home | Key::Char('t') => self.moved(|n| n.jump_to_today(today)),
            Key::Enter | Key::Char(' ') => self.navigation.toggle_selection_mode(),
            _ => {}
        }
    }

    fn selection_key(&mut self, key: Key, today: Date) {
        let nav = &mut self.navigation;
        match key {
            Key::Enter | Key::Char(' ') => nav.toggle_selection_mode(),
            Key::Left | Key::Char('h') => nav.select_prev_day(),
            Key::Right | Key::Char('l') => nav.select_next_day(),
            Key::Up | Key::Char('k') | Key::PageUp => nav.select_prev_week(),
            Key::Down | Key::Char('j') | Key::PageDown => nav.select_next_week(),
            Key::Home | Key::Char('t') => self.moved(|n| n.jump_to_today(today)),
            _ => {}
        }
    }

    fn year_key(&mut self, key: Key, today: Date) {
        match key {
            Key::Left | Key::Char('h') => self.navigation.focus_prev_month(),
            Key::Right | Key::Char('l') => self.navigation.focus_next_month(),
            Key::Up | Key::Char('k') | Key::PageUp => self.moved(Navigation::prev_year),
            Key::Down | Key::Char('j') | Key::PageDown => self.moved(Navigation::next_year),
            Key::Home | Key::Char('t') => self.moved(|n| n.jump_to_today(today)),
            Key::Enter => self.moved(Navigation::enter_month_mode),
            _ => {}
        }
    }
}

impl Screen for CalendarScreen {
    fn key(&mut self, key: Key, today: Date) -> Flow {
        match key {
            Key::Char('q') | Key::Interrupt => return Flow::Quit,
            Key::Esc | Key::Char('y') => self.set_mode(Mode::Year),
            Key::Char('m') => self.set_mode(Mode::Month),
            _ => match self.navigation.mode {
                Mode::Month if self.navigation.selection_mode => self.selection_key(key, today),
                Mode::Month => self.month_key(key, today),
                Mode::Year => self.year_key(key, today),
            },
        }
        Flow::Continue
    }

    /// Moves "today" to `today` if the date has changed (the calendar stayed open past
    /// midnight). Returns whether it did, so the screen is redrawn.
    fn set_today(&mut self, today: Date) -> bool {
        if self.navigation.today == today {
            return false;
        }
        self.navigation.today = today;
        true
    }
}
