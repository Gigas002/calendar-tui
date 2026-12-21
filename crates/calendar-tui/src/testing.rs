//! Fakes for the ports, shared by the unit tests (docs/ARCHITECTURE.md §7.7).

use std::collections::VecDeque;
use std::io;
use std::time::Duration;

use calendar_tui_core::clock::ManualClock;

use crate::ui::input::{Events, Input, Key};

/// One step of a script.
#[derive(Debug, Clone, Copy)]
pub enum Step {
    /// A key comes.
    Key(Key),
    /// The terminal is resized.
    Resize,
    /// Nothing comes: the clock moves on by the wait's timeout.
    Wait,
}

/// Input from a script, moving a [`ManualClock`] when the loop waits, and remembering how
/// long each wait was allowed to take.
pub struct Scripted<'a> {
    steps: VecDeque<Step>,
    clock: &'a ManualClock,
    /// The timeout of each call, in order.
    pub timeouts: Vec<Duration>,
}

impl<'a> Scripted<'a> {
    /// Plays `steps` in order, against `clock`.
    pub fn new(clock: &'a ManualClock, steps: impl IntoIterator<Item = Step>) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            clock,
            timeouts: Vec::new(),
        }
    }
}

impl Events for Scripted<'_> {
    /// The next step; once the script has ended, an error, so a screen that never quits
    /// fails its test instead of hanging it.
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Input>> {
        self.timeouts.push(timeout);
        match self.steps.pop_front() {
            Some(Step::Key(key)) => Ok(Some(Input::Key(key))),
            Some(Step::Resize) => Ok(Some(Input::Resize)),
            Some(Step::Wait) => {
                self.clock.advance(timeout);
                Ok(None)
            }
            None => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the script ended before the screen quit",
            )),
        }
    }
}
