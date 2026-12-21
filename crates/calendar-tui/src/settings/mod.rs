//! The settings: the flags, the config and the theme resolved into the values the calendar
//! runs with. What is on screen is the calendar screen's state, not a setting.

use calendar_tui_core::date::WeekStart;
use calendar_tui_core::navigation::Mode;
use calendar_tui_ui::tokens::palette::Palette;

use crate::cli::Cli;
use crate::config::Config;
use crate::error::Error;
use crate::theme::Theme;

#[cfg(test)]
mod tests;

/// What the calendar runs with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// The first column of a month.
    pub week_start: WeekStart,
    /// Whether to show ISO week numbers.
    pub show_week_numbers: bool,
    /// How the status line writes today (strftime).
    pub date_format: String,
    /// How the month view's header writes the month (strftime).
    pub month_year_format: String,
    /// The look.
    pub palette: Palette,
    /// Month or year, at start.
    pub default_mode: Mode,
}

impl Settings {
    /// The settings `config` and `theme` give.
    pub fn resolve(config: &Config, theme: &Theme) -> Result<Self, Error> {
        Ok(Self {
            week_start: config.week_start(),
            show_week_numbers: config.show_week_numbers(),
            date_format: config.date_format().to_string(),
            month_year_format: config.month_year_format().to_string(),
            palette: theme.resolve()?,
            default_mode: config.default_mode(),
        })
    }

    /// The settings for this command line, `config` and `theme`. No flag sets anything the
    /// config does: `--config` and `--theme` only choose the files.
    pub fn from_cli(cli: &Cli, config: Config, theme: Theme) -> Result<Self, Error> {
        let _ = cli;
        Self::resolve(&config, &theme)
    }
}
