//! The application: checks for a terminal, sets it up, runs the calendar screen in the
//! [`ui`] loop until the user quits, and restores the terminal, also after a panic.

use std::io::{self, IsTerminal, Stdout, stdout};
use std::sync::atomic::{AtomicBool, Ordering};

use calendar_tui_core::clock::{Clock, SystemClock};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::ExecutableCommand;
use ratatui::crossterm::cursor::Show;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};

use crate::error::Error;
use crate::screens::calendar::CalendarScreen;
use crate::settings::Settings;
use crate::ui::{self, input};

#[cfg(test)]
mod tests;

struct Tty {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

/// Whether raw mode and the alternate screen are on, so they're undone exactly once: leaving
/// the alternate screen twice moves the cursor back over whatever was printed in between.
static TERMINAL_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Puts the terminal back the way the shell expects it, once. Errors are ignored: this runs
/// on the way out, where there's nothing better to do.
fn restore_terminal() {
    if !TERMINAL_ACTIVE.swap(false, Ordering::SeqCst) {
        return;
    }
    let _ = disable_raw_mode();
    let _ = stdout().execute(LeaveAlternateScreen);
    let _ = stdout().execute(Show);
}

impl Tty {
    fn enter() -> Result<Self, Error> {
        // A panic prints its message before unwinding drops the `Tty`, so without this the
        // message lands on the alternate screen and is wiped when it's left.
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore_terminal();
            previous(info);
        }));

        TERMINAL_ACTIVE.store(true, Ordering::SeqCst);
        let setup = || -> io::Result<_> {
            enable_raw_mode()?;
            stdout().execute(EnterAlternateScreen)?;
            Terminal::new(CrosstermBackend::new(stdout()))
        };
        match setup() {
            Ok(terminal) => Ok(Self { terminal }),
            // Half set up (raw mode on, no alternate screen): undo what was done.
            Err(err) => {
                restore_terminal();
                Err(Error::Terminal(err))
            }
        }
    }
}

impl Drop for Tty {
    fn drop(&mut self) {
        restore_terminal();
    }
}

/// Runs the calendar until the user quits.
///
/// # Errors
///
/// [`Error::NotATty`] when standard output isn't a terminal (checked before anything is
/// drawn); [`Error::Terminal`] when the terminal fails.
pub fn run(settings: Settings) -> Result<(), Error> {
    if !io::stdout().is_terminal() {
        return Err(Error::NotATty);
    }
    let clock = SystemClock;
    let mut screen = screen(settings, &clock);
    let mut tty = Tty::enter()?;
    ui::run(
        &mut screen,
        &mut input::Terminal,
        &clock,
        &mut |s: &CalendarScreen| tty.terminal.draw(|frame| s.draw(frame)).map(|_| ()),
    )
    .map_err(Error::Terminal)
}

/// The screen the calendar starts on: today by `clock`, in the configured mode.
fn screen(settings: Settings, clock: &dyn Clock) -> CalendarScreen {
    CalendarScreen::new(settings, clock.today())
}
