//! A panel: a bordered box, or, where lines are short, an open one (a title line above and
//! a column of space each side).

use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Modifier;
use ratatui::widgets::{Block, Borders, Paragraph, Widget};

use crate::tokens::palette::Palette;

#[cfg(test)]
mod tests;

/// A panel's title and whether it has the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Panel<'a> {
    /// Shown in the top border (or on the title line).
    pub title: Option<&'a str>,
    /// Drawn in the selected color.
    pub focused: bool,
}

impl<'a> Panel<'a> {
    /// The bordered box, for a widget to draw itself in.
    pub fn block(self, palette: &Palette) -> Block<'a> {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(palette.border(self.focused))
            .style(palette.surface());
        match self.title {
            Some(title) => block.title(format!(" {title} ")),
            None => block,
        }
    }

    /// Draws the open panel in `area`: the title centred on the first line, reversed when
    /// focused. Returns the room below it, a column in from each side.
    pub fn render_open(self, palette: &Palette, area: Rect, buf: &mut Buffer) -> Rect {
        let mut style = palette.border(self.focused);
        if self.focused {
            style = style.add_modifier(Modifier::REVERSED);
        }
        Paragraph::new(format!(" {} ", self.title.unwrap_or_default()))
            .style(style)
            .alignment(Alignment::Center)
            .render(Rect { height: 1, ..area }, buf);
        Rect {
            x: area.x + 1,
            y: area.y + 1,
            width: area.width.saturating_sub(2),
            height: area.height.saturating_sub(1),
        }
    }
}
