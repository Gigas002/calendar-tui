use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::widgets::Widget;

use super::Panel;
use crate::tokens::palette::Palette;

fn lines(buf: &Buffer) -> Vec<String> {
    (0..buf.area.height)
        .map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

#[test]
fn a_bordered_panel_shows_its_title_in_the_border() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 12, 3));
    Panel {
        title: Some("Today"),
        focused: false,
    }
    .block(&Palette::default())
    .render(buf.area, &mut buf);
    assert_eq!(
        lines(&buf),
        ["┌ Today ───┐", "│          │", "└──────────┘"]
    );
}

#[test]
fn a_focused_panel_takes_the_selected_color() {
    let p = Palette::default();
    let mut buf = Buffer::empty(Rect::new(0, 0, 6, 3));
    Panel {
        title: None,
        focused: true,
    }
    .block(&p)
    .render(buf.area, &mut buf);
    assert_eq!(buf[(0, 0)].fg, p.selected.to_color());
    assert!(buf[(0, 0)].modifier.contains(Modifier::BOLD));
}

#[test]
fn an_open_panel_has_a_title_line_and_side_columns() {
    let p = Palette::default();
    let mut buf = Buffer::empty(Rect::new(0, 0, 9, 4));
    let inner = Panel {
        title: Some("Jan"),
        focused: true,
    }
    .render_open(&p, buf.area, &mut buf);
    assert_eq!(inner, Rect::new(1, 1, 7, 3));
    assert_eq!(lines(&buf)[0], "   Jan   ");
    assert!(buf[(4, 0)].modifier.contains(Modifier::REVERSED));
}
