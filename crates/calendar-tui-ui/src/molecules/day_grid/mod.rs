//! Weeks of days in rows, each with its week number on the left when there's room: a
//! month's grid, large, or a year view's mini month, small.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::columns::{column_rects, split_week_column};
use crate::atoms::day::Day;
use crate::atoms::week_number::WeekNumber;
use crate::tokens::palette::Palette;

#[cfg(test)]
mod tests;

/// How a grid is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    /// The weeks share the height, each day on its cell's middle line, today underlined.
    Large,
    /// [`SMALL_ROWS`] rows of equal height (spare lines stay below), each day on its cell's
    /// first line.
    Small,
}

/// The rows a small grid always has room for: the most weeks a month spans.
pub const SMALL_ROWS: u16 = 6;

impl Size {
    /// How wide the week-number column is.
    pub fn week_column_width(self) -> u16 {
        match self {
            Self::Large => 4,
            Self::Small => 3,
        }
    }
}

/// A week: its number and its seven days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Week {
    /// The ISO week number.
    pub number: i8,
    /// The days, first column first.
    pub days: [Day; 7],
}

/// The weeks of a grid.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DayGrid {
    /// The rows, top first.
    pub weeks: Vec<Week>,
}

impl DayGrid {
    /// Draws the grid in `area` at `size`, with the week numbers when `week_numbers`.
    pub fn render(
        &self,
        size: Size,
        week_numbers: bool,
        palette: &Palette,
        area: Rect,
        buf: &mut Buffer,
    ) {
        let row_height = match size {
            Size::Large => {
                if area.width == 0 || area.height == 0 {
                    return;
                }
                (area.height / self.weeks.len().max(1) as u16).max(1)
            }
            Size::Small => {
                if area.height < SMALL_ROWS {
                    return;
                }
                area.height / SMALL_ROWS
            }
        };
        let columns = split_week_column(area, week_numbers, size.week_column_width());
        let day_cols = column_rects(columns.days, 7);
        let bottom = area.y.saturating_add(area.height);

        for (index, week) in self.weeks.iter().enumerate() {
            let y = area.y.saturating_add(index as u16 * row_height);
            if y >= bottom {
                break;
            }
            let height = row_height.min(bottom - y);
            if let Some(week_col) = columns.week_col {
                let cell = Rect {
                    y,
                    height,
                    ..week_col
                };
                WeekNumber(week.number).render(palette, cell, buf);
            }
            for (day, col) in week.days.iter().zip(&day_cols) {
                if col.width == 0 || height == 0 {
                    continue;
                }
                let line_y = match size {
                    Size::Large => y + height.saturating_sub(1) / 2,
                    Size::Small => y,
                };
                let line = Rect {
                    y: line_y,
                    height: 1,
                    ..*col
                };
                day.render(palette, size == Size::Large, line, buf);
            }
        }
    }
}
