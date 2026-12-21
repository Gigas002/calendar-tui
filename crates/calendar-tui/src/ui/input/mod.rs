//! Keys: the terminal's events into the few inputs the screen reads, and [`Events`], the
//! port they come through.
//!
//! Only presses count: some terminals also report releases and repeats, and holding a key
//! must not act twice per press.

use std::io;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

#[cfg(test)]
mod tests;

/// A key the screen reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// A printable character, whatever the modifiers (Space is `' '`).
    Char(char),
    /// Enter.
    Enter,
    /// Escape.
    Esc,
    /// An arrow key.
    Left,
    /// An arrow key.
    Right,
    /// An arrow key.
    Up,
    /// An arrow key.
    Down,
    /// Home.
    Home,
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// Ctrl-C: stop now.
    Interrupt,
}

/// What happened at the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// A key was pressed.
    Key(Key),
    /// The terminal changed size.
    Resize,
}

/// The key a terminal key event means, if it is a press the screen reads.
pub fn key(e: KeyEvent) -> Option<Key> {
    if e.kind != KeyEventKind::Press {
        return None;
    }
    Some(match e.code {
        KeyCode::Char('c') if e.modifiers.contains(KeyModifiers::CONTROL) => Key::Interrupt,
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Esc,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Home => Key::Home,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        _ => return None,
    })
}

/// The input a terminal event means, if any.
pub fn input(e: Event) -> Option<Input> {
    match e {
        Event::Key(e) => key(e).map(Input::Key),
        Event::Resize(..) => Some(Input::Resize),
        _ => None,
    }
}

/// Where input comes from.
pub trait Events {
    /// The next input, waiting at most `timeout`; none if none came.
    ///
    /// # Errors
    ///
    /// The terminal's.
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Input>>;
}

/// The real terminal's input.
#[derive(Debug)]
pub struct Terminal;

impl Events for Terminal {
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Input>> {
        if !event::poll(timeout)? {
            return Ok(None);
        }
        Ok(input(event::read()?))
    }
}
