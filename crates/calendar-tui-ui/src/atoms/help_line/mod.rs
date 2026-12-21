//! The line that says what the keys do, centred and dimmed.

use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::widgets::{Paragraph, Widget};

use crate::tokens::palette::Palette;

#[cfg(test)]
mod tests;

/// The keys and what they do, as one line of text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpLine<'a>(pub &'a str);

impl HelpLine<'_> {
    /// Draws it centred in `area`.
    pub fn render(self, palette: &Palette, area: Rect, buf: &mut Buffer) {
        Paragraph::new(self.0)
            .style(palette.dim())
            .alignment(Alignment::Center)
            .render(area, buf);
    }
}
