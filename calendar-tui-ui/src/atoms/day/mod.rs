//! One day's number, styled by what the day is: today, selected, a weekend, or a day of the
//! neighbouring month.

use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::tokens::palette::Palette;

#[cfg(test)]
mod tests;

/// What a day is, as far as its look goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Look {
    /// It is today.
    pub today: bool,
    /// It belongs to the month shown (otherwise it pads a week).
    pub in_month: bool,
    /// It is the selected day.
    pub selected: bool,
    /// It is a Saturday or a Sunday.
    pub weekend: bool,
}

/// A day of the month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day {
    /// Its number, 1 to 31.
    pub number: i8,
    /// What it is.
    pub look: Look,
}

impl Day {
    /// Its style: today in the today color, bold, and underlined when `large`, whatever else
    /// it is; then a neighbouring month's day, the selection (reversed), a weekend day, or
    /// plain text. A selected today is reversed too.
    pub fn style(&self, palette: &Palette, large: bool) -> Style {
        let look = self.look;
        if look.today {
            let mut style = palette
                .on_surface(palette.today)
                .add_modifier(Modifier::BOLD);
            if large {
                style = style.add_modifier(Modifier::UNDERLINED);
            }
            if look.selected {
                style = style.add_modifier(Modifier::REVERSED);
            }
            return style;
        }
        let base = palette.text();
        if !look.in_month {
            palette.other_month.fg(base)
        } else if look.selected {
            palette.selected.fg(base).add_modifier(Modifier::REVERSED)
        } else if look.weekend {
            palette.weekend.fg(base)
        } else {
            base
        }
    }

    /// Draws the number centred on the first line of `area`.
    pub fn render(&self, palette: &Palette, large: bool, area: Rect, buf: &mut Buffer) {
        let line = Line::from(Span::styled(
            self.number.to_string(),
            self.style(palette, large),
        ));
        Paragraph::new(line)
            .alignment(Alignment::Center)
            .render(area, buf);
    }
}
