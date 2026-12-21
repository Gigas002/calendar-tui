//! Draws the calendar screen from its [`CalendarVm`]: the month view (status, header,
//! weekday names, the grid, the help line) or the year view, which fits itself to the
//! terminal ([`YearLayout`]).

use calendar_tui_ui::atoms::help_line::HelpLine;
use calendar_tui_ui::molecules::columns::{column_rects, split_week_column};
use calendar_tui_ui::molecules::day_grid::{SMALL_ROWS, Size};
use calendar_tui_ui::molecules::panel::Panel;
use calendar_tui_ui::tokens::palette::Palette;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Flex, Layout, Rect};
use ratatui::widgets::{Clear, Paragraph, Wrap};

use super::view_model::{CalendarVm, MonthVm, YearVm};
use crate::widgets::{mini_month, month_grid};

#[cfg(test)]
mod tests;

const WEEK_NUMBER_HEADER: &str = "Wk";

/// Columns a week of days needs to stay readable: two digits and a space per day.
const DAYS_WIDTH: u16 = 7 * 3;
/// Lines above and below the months: margin, boxed status and header, help line, margin.
const FULL_CHROME_HEIGHT: u16 = 1 + 3 + 3 + 1 + 1;
/// Lines above and below the months when space is short: one status line and the help line.
const COMPACT_CHROME_HEIGHT: u16 = 1 + 1;

/// Draws `vm` over the whole frame in `palette`.
pub fn draw(vm: &CalendarVm, palette: &Palette, frame: &mut Frame) {
    let area = frame.area();
    frame.render_widget(Clear, area);
    if !palette.background.is_transparent() {
        frame.render_widget(Paragraph::new("").style(palette.surface()), area);
    }
    match vm {
        CalendarVm::Month(vm) => draw_month(vm, palette, frame),
        CalendarVm::Year(vm) => draw_year(vm, palette, frame),
    }
}

fn draw_month(vm: &MonthVm, palette: &Palette, frame: &mut Frame) {
    let [status, header, weekdays, grid, help] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .margin(1)
    .areas(frame.area());

    draw_status(&vm.status, palette, frame, status);
    draw_header(&vm.header, palette, frame, header);

    let columns = split_week_column(weekdays, vm.week_numbers, Size::Large.week_column_width());
    let label = palette.label();
    if let Some(week_col) = columns.week_col {
        let widget = Paragraph::new(WEEK_NUMBER_HEADER)
            .style(label)
            .alignment(Alignment::Center);
        frame.render_widget(widget, week_col);
    }
    for (name, col) in vm.weekdays.iter().zip(column_rects(columns.days, 7)) {
        let widget = Paragraph::new(*name)
            .style(label)
            .alignment(Alignment::Center);
        frame.render_widget(widget, col);
    }

    month_grid::render(&vm.grid, vm.week_numbers, palette, grid, frame.buffer_mut());
    HelpLine(vm.help).render(palette, help, frame.buffer_mut());
}

/// Today's date, boxed and titled.
fn draw_status(text: &str, palette: &Palette, frame: &mut Frame, area: Rect) {
    let panel = Panel {
        title: Some("Today"),
        focused: false,
    };
    let widget = Paragraph::new(text)
        .style(palette.on_surface(palette.status))
        .block(panel.block(palette));
    frame.render_widget(widget, area);
}

/// What's shown, boxed and centred.
fn draw_header(text: &str, palette: &Palette, frame: &mut Frame, area: Rect) {
    let widget = Paragraph::new(text)
        .style(palette.on_surface(palette.header))
        .alignment(Alignment::Center)
        .block(Panel::default().block(palette));
    frame.render_widget(widget, area);
}

/// How the year view fits the terminal: how many months per row, how much decoration, and
/// whether there's room for week numbers. [`YearLayout::choose`] tries the roomiest first and
/// steps down, so the days stay readable (three columns each) at every size it accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YearLayout {
    /// 4, 3 or 2: twelve months in 3, 4 or 6 rows.
    pub per_row: u16,
    /// Boxed status and header with a margin (otherwise one status line).
    pub full_chrome: bool,
    /// Months in boxes (otherwise a title line and a column of space each side).
    pub bordered: bool,
    /// Week numbers beside the days.
    pub week_numbers: bool,
}

impl YearLayout {
    /// The roomiest layout that fits `width` x `height`, or `None` when even the tightest
    /// doesn't. Week numbers are dropped only if no layout fits with them.
    pub fn choose(width: u16, height: u16, week_numbers: bool) -> Option<Self> {
        let week_options: &[bool] = if week_numbers {
            &[true, false]
        } else {
            &[false]
        };
        for &week_numbers in week_options {
            for per_row in [4, 3, 2] {
                for (full_chrome, bordered) in [(true, true), (false, true), (false, false)] {
                    let layout = Self {
                        per_row,
                        full_chrome,
                        bordered,
                        week_numbers,
                    };
                    if layout.width() <= width && layout.height() <= height {
                        return Some(layout);
                    }
                }
            }
        }
        None
    }

    /// The layout that needs the least room.
    pub const TIGHTEST: Self = Self {
        per_row: 4,
        full_chrome: false,
        bordered: false,
        week_numbers: false,
    };

    fn rows(self) -> u16 {
        12 / self.per_row
    }

    /// Width one month needs: its days, the week-number column, and a border or padding.
    fn month_width(self) -> u16 {
        let week = if self.week_numbers {
            Size::Small.week_column_width()
        } else {
            0
        };
        DAYS_WIDTH + week + 2
    }

    fn month_height(self) -> u16 {
        // Six week rows, plus a border above and below, or a title line.
        SMALL_ROWS + if self.bordered { 2 } else { 1 }
    }

    /// The columns it needs.
    pub fn width(self) -> u16 {
        let margin = if self.full_chrome { 2 } else { 0 };
        self.per_row * self.month_width() + margin
    }

    /// The lines it needs.
    pub fn height(self) -> u16 {
        let chrome = if self.full_chrome {
            FULL_CHROME_HEIGHT
        } else {
            COMPACT_CHROME_HEIGHT
        };
        chrome + self.rows() * self.month_height()
    }
}

fn draw_year(vm: &YearVm, palette: &Palette, frame: &mut Frame) {
    let area = frame.area();
    let Some(layout) = YearLayout::choose(area.width, area.height, vm.week_numbers) else {
        draw_too_small(palette, frame, area);
        return;
    };

    let months_area = if layout.full_chrome {
        let [status, header, months, help] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .margin(1)
        .areas(area);
        draw_status(&vm.status, palette, frame, status);
        draw_header(&vm.header, palette, frame, header);
        HelpLine(vm.help).render(palette, help, frame.buffer_mut());
        months
    } else {
        let [status, months, help] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(area);
        let widget = Paragraph::new(vm.status_line.as_str())
            .style(palette.on_surface(palette.status))
            .alignment(Alignment::Center);
        frame.render_widget(widget, status);
        HelpLine(vm.help).render(palette, help, frame.buffer_mut());
        months
    };

    if months_area.width == 0 || months_area.height == 0 || vm.months.len() < 12 {
        return;
    }
    let per_row = layout.per_row as usize;
    let row_count = 12 / per_row;
    let rows = Layout::vertical(vec![Constraint::Ratio(1, row_count as u32); row_count])
        .split(months_area);
    for (row, row_area) in rows.iter().enumerate() {
        let cols = Layout::horizontal(vec![Constraint::Ratio(1, per_row as u32); per_row])
            .split(*row_area);
        for (col, month_area) in cols.iter().enumerate() {
            mini_month::render(
                &vm.months[row * per_row + col],
                layout.bordered,
                layout.week_numbers,
                palette,
                *month_area,
                frame.buffer_mut(),
            );
        }
    }
}

fn draw_too_small(palette: &Palette, frame: &mut Frame, area: Rect) {
    let tightest = YearLayout::TIGHTEST;
    let text = format!(
        "The year view needs at least {}x{} (this terminal is {}x{}). m: month view, q: quit",
        tightest.width(),
        tightest.height(),
        area.width,
        area.height
    );
    let widget = Paragraph::new(text)
        .style(palette.text())
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    let [middle] = Layout::vertical([Constraint::Length(3)])
        .flex(Flex::Center)
        .areas(area);
    frame.render_widget(widget, middle);
}
