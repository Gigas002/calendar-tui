//! A grid's columns: an optional week-number column on the left, and the days' columns,
//! equal to within one cell.

use ratatui::layout::Rect;

#[cfg(test)]
mod tests;

/// The columns of a grid row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridColumns {
    /// The week numbers' column, when there is one.
    pub week_col: Option<Rect>,
    /// Where the days go.
    pub days: Rect,
}

/// Splits `area` into a `week_width` wide week-number column (when `show`, and there's room
/// for more) and the rest for the days.
pub fn split_week_column(area: Rect, show: bool, week_width: u16) -> GridColumns {
    if !show || area.width <= week_width {
        return GridColumns {
            week_col: None,
            days: area,
        };
    }
    GridColumns {
        week_col: Some(Rect {
            width: week_width,
            ..area
        }),
        days: Rect {
            x: area.x + week_width,
            width: area.width.saturating_sub(week_width),
            ..area
        },
    }
}

/// `count` columns across `area`, the first ones a cell wider when it doesn't divide.
pub fn column_rects(area: Rect, count: u16) -> Vec<Rect> {
    let count = count.max(1);
    let base = area.width / count;
    let extra = area.width % count;
    let mut x = area.x;
    (0..count)
        .map(|i| {
            let width = base + u16::from(i < extra);
            let rect = Rect { x, width, ..area };
            x += width;
            rect
        })
        .collect()
}
