//! A color as `#RRGGBB` or `#RRGGBBAA`.
//!
//! Terminals don't blend: an alpha of 0 leaves that layer unset (the terminal shows
//! through), any other alpha draws the color opaque.

use ratatui::style::{Color, Style};

#[cfg(test)]
mod tests;

/// A color with an alpha channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
    /// Alpha: 0 is transparent, anything else opaque.
    pub a: u8,
}

impl Rgba {
    /// The alpha of an opaque color.
    pub const OPAQUE: u8 = 255;

    /// Whether the color leaves the terminal's own showing.
    pub fn is_transparent(self) -> bool {
        self.a == 0
    }

    /// The terminal color (alpha dropped).
    pub fn to_color(self) -> Color {
        Color::Rgb(self.r, self.g, self.b)
    }

    /// `style` with this as its foreground, unless transparent.
    pub fn fg(self, style: Style) -> Style {
        if self.is_transparent() {
            style
        } else {
            style.fg(self.to_color())
        }
    }

    /// `style` with this as its background, unless transparent.
    pub fn bg(self, style: Style) -> Style {
        if self.is_transparent() {
            style
        } else {
            style.bg(self.to_color())
        }
    }

    /// Parses `#RRGGBB` or `#RRGGBBAA` (the `#` is optional).
    ///
    /// # Errors
    ///
    /// What's wrong with `value`, in words.
    pub fn parse(value: &str) -> Result<Self, &'static str> {
        let hex = value.trim();
        let hex = hex.strip_prefix('#').unwrap_or(hex);
        // Checked before slicing: a multi-byte character would put a slice boundary inside
        // it, and `from_str_radix` alone would accept a sign ("+f").
        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("expected hex digits: #RRGGBB or #RRGGBBAA");
        }
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).expect("two hex digits");
        match hex.len() {
            6 => Ok(Self {
                r: byte(0),
                g: byte(2),
                b: byte(4),
                a: Self::OPAQUE,
            }),
            8 => Ok(Self {
                r: byte(0),
                g: byte(2),
                b: byte(4),
                a: byte(6),
            }),
            _ => Err("expected #RRGGBB or #RRGGBBAA"),
        }
    }
}
