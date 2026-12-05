use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use super::HelpLine;
use crate::tokens::palette::Palette;

#[test]
fn centred_and_dimmed() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 10, 1));
    HelpLine("q quit").render(&Palette::default(), buf.area, &mut buf);
    let text: String = buf.content().iter().map(|c| c.symbol()).collect();
    assert_eq!(text, "  q quit  ");
    assert!(buf[(2, 0)].modifier.contains(Modifier::DIM));
}
