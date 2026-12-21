use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers,
};

use super::{Input, Key, input, key};

fn press(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

#[test]
fn ctrl_c_interrupts_and_other_characters_keep_their_modifiers() {
    assert_eq!(
        key(press(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Some(Key::Interrupt)
    );
    assert_eq!(
        key(press(KeyCode::Char('c'), KeyModifiers::NONE)),
        Some(Key::Char('c'))
    );
    // As before the refactor: a character acts whatever the modifiers (Ctrl-Q quits too).
    assert_eq!(
        key(press(KeyCode::Char('q'), KeyModifiers::CONTROL)),
        Some(Key::Char('q'))
    );
}

#[test]
fn navigation_keys_map_and_others_are_ignored() {
    for (code, want) in [
        (KeyCode::Enter, Key::Enter),
        (KeyCode::Esc, Key::Esc),
        (KeyCode::Left, Key::Left),
        (KeyCode::Right, Key::Right),
        (KeyCode::Up, Key::Up),
        (KeyCode::Down, Key::Down),
        (KeyCode::Home, Key::Home),
        (KeyCode::PageUp, Key::PageUp),
        (KeyCode::PageDown, Key::PageDown),
    ] {
        assert_eq!(key(press(code, KeyModifiers::NONE)), Some(want));
    }
    assert_eq!(key(press(KeyCode::Tab, KeyModifiers::NONE)), None);
}

#[test]
fn only_presses_count() {
    let release = KeyEvent {
        kind: KeyEventKind::Release,
        state: KeyEventState::NONE,
        ..press(KeyCode::Char('q'), KeyModifiers::NONE)
    };
    assert_eq!(key(release), None);
}

#[test]
fn a_resize_is_input_and_focus_is_not() {
    assert_eq!(input(Event::Resize(80, 24)), Some(Input::Resize));
    assert_eq!(input(Event::FocusGained), None);
    assert_eq!(
        input(Event::Key(press(KeyCode::Char('t'), KeyModifiers::NONE))),
        Some(Input::Key(Key::Char('t')))
    );
}
