//! An ISO week number beside a week of days, dimmed.

use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::widgets::{Paragraph, Widget};

use crate::tokens::palette::Palette;

#[cfg(test)]
mod tests;

/// A week number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekNumber(pub i8);

impl WeekNumber {
    /// Draws it centred in `area`, on its middle line.
    pub fn render(self, palette: &Palette, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let line = Rect {
            y: area.y + area.height.saturating_sub(1) / 2,
            height: 1,
            ..area
        };
        Paragraph::new(self.0.to_string())
            .style(palette.dim())
            .alignment(Alignment::Center)
            .render(line, buf);
    }
}
