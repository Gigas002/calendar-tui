use ratatui::layout::Rect;

use super::{column_rects, split_week_column};

#[test]
fn columns_split_the_width_evenly() {
    let area = Rect::new(0, 0, 20, 1);
    let cols = column_rects(area, 7);
    assert_eq!(cols.len(), 7);
    assert_eq!(cols.iter().map(|r| r.width).sum::<u16>(), area.width);
    let min = cols.iter().map(|r| r.width).min().unwrap();
    let max = cols.iter().map(|r| r.width).max().unwrap();
    assert!(max - min <= 1, "column widths should differ by at most 1");
    assert_eq!(cols.last().unwrap().right(), area.right());
}

#[test]
fn the_week_column_takes_a_fixed_width() {
    let columns = split_week_column(Rect::new(0, 0, 40, 1), true, 4);
    assert_eq!(columns.week_col.unwrap().width, 4);
    assert_eq!(columns.days.width, 36);
    assert_eq!(columns.days.x, 4);
}

#[test]
fn no_week_column_when_hidden_or_without_room() {
    let area = Rect::new(0, 0, 4, 1);
    assert_eq!(split_week_column(area, true, 4).week_col, None);
    assert_eq!(
        split_week_column(Rect::new(0, 0, 40, 1), false, 4)
            .days
            .width,
        40
    );
}
