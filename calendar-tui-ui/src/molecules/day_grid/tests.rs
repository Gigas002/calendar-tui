use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::{DayGrid, SMALL_ROWS, Size, Week};
use crate::atoms::day::{Day, Look};
use crate::tokens::palette::Palette;

/// Two weeks: 1 to 7 (week 9) and 8 to 14 (week 10).
fn grid() -> DayGrid {
    let week = |number: i8, first: i8| Week {
        number,
        days: std::array::from_fn(|i| Day {
            number: first + i as i8,
            look: Look {
                in_month: true,
                ..Look::default()
            },
        }),
    };
    DayGrid {
        weeks: vec![week(9, 1), week(10, 8)],
    }
}

fn lines(size: Size, week_numbers: bool, width: u16, height: u16) -> Vec<String> {
    let mut buf = Buffer::empty(Rect::new(0, 0, width, height));
    grid().render(size, week_numbers, &Palette::default(), buf.area, &mut buf);
    (0..height)
        .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .map(|line| line.trim_end().to_string())
        .collect()
}

#[test]
fn large_weeks_share_the_height_each_day_on_its_middle_line() {
    assert_eq!(
        lines(Size::Large, true, 25, 6),
        [
            "",
            "  9  1  2  3  4  5  6  7",
            "",
            "",
            " 10  8  9 10 11 12 13 14",
            "",
        ]
    );
}

#[test]
fn small_grids_keep_six_rows_and_days_on_the_first_line() {
    let small = lines(Size::Small, true, 24, SMALL_ROWS * 2);
    assert_eq!(small[0], " 9  1  2  3  4  5  6  7");
    assert_eq!(small[2], "10  8  9 10 11 12 13 14");
    assert!(small[4..].iter().all(String::is_empty));
}

#[test]
fn small_grids_draw_nothing_below_six_lines() {
    assert!(
        lines(Size::Small, false, 21, SMALL_ROWS - 1)
            .iter()
            .all(String::is_empty)
    );
}

#[test]
fn without_week_numbers_the_days_take_the_width() {
    assert_eq!(lines(Size::Large, false, 21, 2)[0], " 1  2  3  4  5  6  7");
}
