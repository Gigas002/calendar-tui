use ratatui::style::{Modifier, Style};

use super::Palette;
use crate::tokens::color::Rgba;

#[test]
fn defaults_are_the_dark_palette() {
    let p = Palette::default();
    assert_eq!(p.background, Rgba::parse("#1e1e2e").unwrap());
    assert_eq!(p.other_month, Rgba::parse("#6c7086").unwrap());
    assert_eq!(p.today.a, Rgba::OPAQUE);
}

#[test]
fn text_styles_sit_on_the_background() {
    let p = Palette::default();
    assert_eq!(p.surface().bg, Some(p.background.to_color()));
    assert_eq!(p.text().fg, Some(p.foreground.to_color()));
    assert!(p.label().add_modifier.contains(Modifier::BOLD));
    assert!(p.dim().add_modifier.contains(Modifier::DIM));
    assert_eq!(p.on_surface(p.header).fg, Some(p.header.to_color()));
}

#[test]
fn a_transparent_background_leaves_the_terminal_showing() {
    let p = Palette {
        background: Rgba::parse("#00000000").unwrap(),
        ..Palette::default()
    };
    assert_eq!(p.surface(), Style::default());
    assert_eq!(p.text().bg, None);
}

#[test]
fn a_focused_border_is_the_selected_color_in_bold() {
    let p = Palette::default();
    let focused = p.border(true);
    assert_eq!(focused.fg, Some(p.selected.to_color()));
    assert!(focused.add_modifier.contains(Modifier::BOLD));
    assert_eq!(p.border(false).fg, Some(p.border.to_color()));
    assert_eq!(p.border(false).bg, None);
}
