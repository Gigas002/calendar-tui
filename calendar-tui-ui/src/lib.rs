//! calendar-tui's terminal design system, on `ratatui`: the look and the reusable pieces,
//! taking plain values (numbers, text, flags). It knows nothing of dates or the calendar.
//!
//! Three levels, each built from those below: [`tokens`] (colors, the palette), [`atoms`]
//! (a day, a week number, the help line), [`molecules`] (a panel, a grid's columns, a grid
//! of days).

pub mod atoms;
pub mod molecules;
pub mod tokens;
