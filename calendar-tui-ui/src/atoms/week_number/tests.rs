use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use super::WeekNumber;
use crate::tokens::palette::Palette;

#[test]
fn sits_on_the_middle_line_dimmed() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 4, 3));
    WeekNumber(21).render(&Palette::default(), buf.area, &mut buf);
    let line = |y| (0..4).map(|x| buf[(x, y)].symbol()).collect::<String>();
    assert_eq!(line(0), "    ");
    assert_eq!(line(1), " 21 ");
    assert!(buf[(1, 1)].modifier.contains(Modifier::DIM));
}

#[test]
fn draws_nothing_without_room() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 4, 1));
    WeekNumber(21).render(&Palette::default(), Rect::new(0, 0, 0, 1), &mut buf);
    assert_eq!(buf, Buffer::empty(Rect::new(0, 0, 4, 1)));
}
