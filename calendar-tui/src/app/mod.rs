use std::io::{self, IsTerminal, Stdout, stdout};
use std::sync::atomic::{AtomicBool, Ordering};

use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::ExecutableCommand;
use ratatui::crossterm::cursor::Show;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};

use crate::error::Error;
use crate::render;
use crate::settings::Settings;
use libcalendar_tui::clock::{Clock, SystemClock};
use libcalendar_tui::date::{Date, until_date_check};
use libcalendar_tui::navigation::Mode;

struct App {
    running: bool,
    settings: Settings,
}

impl App {
    fn new(settings: Settings) -> Self {
        Self {
            running: true,
            settings,
        }
    }

    fn quit(&mut self) {
        self.running = false;
    }

    /// Moves "today" to `today` if the date has changed (the calendar stayed open past
    /// midnight). Returns whether it did, so the screen is redrawn.
    fn set_today(&mut self, today: Date) -> bool {
        if self.settings.view.today == today {
            return false;
        }
        self.settings.view.today = today;
        true
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.quit(),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => self.quit(),
            KeyCode::Esc => self.back_to_year_view(),
            KeyCode::Char('m') => self.set_month_mode(),
            KeyCode::Char('y') => self.set_year_mode(),
            _ => match self.settings.view.mode {
                Mode::Month if self.settings.view.selection_mode => {
                    self.handle_month_selection_key(key);
                }
                Mode::Month => self.handle_month_navigate_key(key),
                Mode::Year => self.handle_year_navigate_key(key),
            },
        }
    }

    fn set_month_mode(&mut self) {
        if self.settings.view.mode == Mode::Month {
            return;
        }
        self.settings.view.enter_month_mode();
        self.settings.sync_view();
    }

    fn set_year_mode(&mut self) {
        if self.settings.view.mode == Mode::Year {
            return;
        }
        self.settings.view.set_mode(Mode::Year);
        self.settings.sync_view();
    }

    fn back_to_year_view(&mut self) {
        if self.settings.view.mode == Mode::Month {
            self.set_year_mode();
        }
    }

    fn handle_month_navigate_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => {
                self.settings.view.prev_month();
                self.settings.sync_view();
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.settings.view.next_month();
                self.settings.sync_view();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.settings.view.prev_year();
                self.settings.sync_view();
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.settings.view.next_year();
                self.settings.sync_view();
            }
            KeyCode::Home | KeyCode::Char('t') => {
                self.settings.view.jump_to_today(SystemClock.today());
                self.settings.sync_view();
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.settings.view.toggle_selection_mode();
            }
            KeyCode::PageUp => {
                self.settings.view.prev_month();
                self.settings.sync_view();
            }
            KeyCode::PageDown => {
                self.settings.view.next_month();
                self.settings.sync_view();
            }
            _ => {}
        }
    }

    fn handle_month_selection_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.settings.view.toggle_selection_mode();
            }
            KeyCode::Left | KeyCode::Char('h') => {
                self.settings.view.select_prev_day();
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.settings.view.select_next_day();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.settings.view.select_prev_week();
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.settings.view.select_next_week();
            }
            KeyCode::PageUp => {
                self.settings.view.select_prev_week();
            }
            KeyCode::PageDown => {
                self.settings.view.select_next_week();
            }
            KeyCode::Home | KeyCode::Char('t') => {
                self.settings.view.jump_to_today(SystemClock.today());
                self.settings.sync_view();
            }
            _ => {}
        }
    }

    fn handle_year_navigate_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => {
                self.settings.view.focus_prev_month();
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.settings.view.focus_next_month();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.settings.view.prev_year();
                self.settings.sync_view();
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.settings.view.next_year();
                self.settings.sync_view();
            }
            KeyCode::Home | KeyCode::Char('t') => {
                self.settings.view.jump_to_today(SystemClock.today());
                self.settings.sync_view();
            }
            KeyCode::Enter => {
                self.settings.view.enter_month_mode();
                self.settings.sync_view();
            }
            KeyCode::PageUp => {
                self.settings.view.prev_year();
                self.settings.sync_view();
            }
            KeyCode::PageDown => {
                self.settings.view.next_year();
                self.settings.sync_view();
            }
            _ => {}
        }
    }
}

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

pub fn run(settings: Settings) -> Result<(), Error> {
    if !io::stdout().is_terminal() {
        return Err(Error::NotATty);
    }

    let mut app = App::new(settings);
    let mut tty = Tty::enter()?;
    let mut redraw = true;

    // Draws only when something changed: a key, a resize, or the date. Between those it
    // sleeps in `poll` until the next midnight (at most a minute), instead of redrawing
    // ten times a second.
    while app.running {
        if redraw {
            tty.terminal
                .draw(|frame| render::draw(frame, &app.settings))
                .map_err(Error::Terminal)?;
            redraw = false;
        }

        let now = jiff::ZonedDateTime::now();
        if event::poll(until_date_check(&now)).map_err(Error::Terminal)? {
            match event::read().map_err(Error::Terminal)? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    app.handle_key(key);
                    redraw = true;
                }
                Event::Resize(..) => redraw = true,
                _ => {}
            }
        }
        if app.set_today(SystemClock.today()) {
            redraw = true;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests;
