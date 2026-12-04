//! The palette: a color for each role in the look, and the styles built from them, so every
//! piece draws the same role the same way.

use ratatui::style::{Modifier, Style};

use super::color::Rgba;

#[cfg(test)]
mod tests;

/// A color for each role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Behind everything.
    pub background: Rgba,
    /// Text.
    pub foreground: Rgba,
    /// Panel borders.
    pub border: Rgba,
    /// Titles: the month or year shown.
    pub header: Rgba,
    /// The status line: today's date.
    pub status: Rgba,
    /// Today's day.
    pub today: Rgba,
    /// The selected day, the focused month.
    pub selected: Rgba,
    /// Saturdays and Sundays.
    pub weekend: Rgba,
    /// Days of the neighbouring months.
    pub other_month: Rgba,
}

/// `#RRGGBB` as an opaque [`Rgba`]; for the defaults.
const fn rgb(hex: u32) -> Rgba {
    Rgba {
        r: (hex >> 16) as u8,
        g: (hex >> 8) as u8,
        b: hex as u8,
        a: Rgba::OPAQUE,
    }
}

impl Default for Palette {
    /// A dark palette: what a missing theme, or a missing key in one, means.
    fn default() -> Self {
        Self {
            background: rgb(0x1e1e2e),
            foreground: rgb(0xcdd6f4),
            border: rgb(0x45475a),
            header: rgb(0xcba6f7),
            status: rgb(0xa6e3a1),
            today: rgb(0xf9e2af),
            selected: rgb(0x89b4fa),
            weekend: rgb(0xf38ba8),
            other_month: rgb(0x6c7086),
        }
    }
}

impl Palette {
    /// Behind a panel: the background.
    pub fn surface(&self) -> Style {
        self.background.bg(Style::default())
    }

    /// `color` as text on the background.
    pub fn on_surface(&self, color: Rgba) -> Style {
        color.fg(self.surface())
    }

    /// Plain text on the background.
    pub fn text(&self) -> Style {
        self.foreground.fg(self.surface())
    }

    /// Text that labels, such as the names of the weekdays.
    pub fn label(&self) -> Style {
        self.text().add_modifier(Modifier::BOLD)
    }

    /// Text that stays in the back: week numbers, the help line.
    pub fn dim(&self) -> Style {
        self.text().add_modifier(Modifier::DIM)
    }

    /// A panel's border; the selected color, bold, when it has the focus.
    pub fn border(&self, focused: bool) -> Style {
        if focused {
            self.selected
                .fg(Style::default())
                .add_modifier(Modifier::BOLD)
        } else {
            self.border.fg(Style::default())
        }
    }
}
