//! The terminal's loop: a [`Screen`] takes keys and the date; [`run`] drives it from a
//! clock and an input source ([`input`]), both injected, and draws through a function it is
//! given, so the loop is tested without a terminal or waiting.
//!
//! It draws only when something changed: a key, a resize, or the date. Between those it
//! waits for input until the date can next change (at most a minute), instead of redrawing
//! many times a second.

pub mod input;

use std::io;

use calendar_tui_core::clock::Clock;
use calendar_tui_core::date::{Date, until_date_check};

use input::{Events, Input, Key};

#[cfg(test)]
mod tests;

/// Whether to keep going.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    /// Go on.
    Continue,
    /// Stop: the user quit.
    Quit,
}

/// What the loop drives.
pub trait Screen {
    /// Handles `key`, pressed when the date is `today`.
    fn key(&mut self, key: Key, today: Date) -> Flow;
    /// Makes `today` the date; whether that changed anything (and needs a redraw).
    fn set_today(&mut self, today: Date) -> bool;
}

/// Runs until the screen quits: draws when something changed, waits for input until the
/// date can next change, hands a key to the screen, then brings it up to the date.
///
/// # Errors
///
/// The input source's or `draw`'s.
pub fn run<S: Screen>(
    screen: &mut S,
    events: &mut dyn Events,
    clock: &dyn Clock,
    draw: &mut dyn FnMut(&S) -> io::Result<()>,
) -> io::Result<()> {
    let mut redraw = true;
    loop {
        if redraw {
            draw(screen)?;
            redraw = false;
        }
        match events.next(until_date_check(&clock.now()))? {
            Some(Input::Key(key)) => {
                if screen.key(key, clock.today()) == Flow::Quit {
                    return Ok(());
                }
                redraw = true;
            }
            Some(Input::Resize) => redraw = true,
            None => {}
        }
        if screen.set_today(clock.today()) {
            redraw = true;
        }
    }
}
