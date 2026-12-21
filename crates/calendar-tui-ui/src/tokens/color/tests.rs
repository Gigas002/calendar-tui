use ratatui::style::Style;

use super::Rgba;

#[test]
fn parses_rgb_and_rgba() {
    assert_eq!(
        Rgba::parse("#ff00ff").unwrap(),
        Rgba {
            r: 255,
            g: 0,
            b: 255,
            a: 255
        }
    );
    assert_eq!(
        Rgba::parse("#1e1e2e00").unwrap(),
        Rgba {
            r: 0x1e,
            g: 0x1e,
            b: 0x2e,
            a: 0
        }
    );
    assert_eq!(
        Rgba::parse("#ff00ff80").unwrap(),
        Rgba {
            r: 255,
            g: 0,
            b: 255,
            a: 128
        }
    );
}

#[test]
fn transparent_leaves_the_layer_unset() {
    let c = Rgba::parse("#1e1e2e00").unwrap();
    assert_eq!(c.bg(Style::default()).bg, None);
    assert_eq!(c.fg(Style::default()).fg, None);
}

#[test]
fn opaque_sets_the_layer() {
    let c = Rgba::parse("#1e1e2eFF").unwrap();
    assert_eq!(c.bg(Style::default()).bg, Some(c.to_color()));
    assert_eq!(c.fg(Style::default()).fg, Some(c.to_color()));
}

#[test]
fn rejects_a_bad_length() {
    assert!(Rgba::parse("#fff").is_err());
}

/// A non-ASCII value of the right byte length put a slice boundary inside a character, which
/// panicked; a sign was accepted as part of a hex pair.
#[test]
fn rejects_non_hex_without_panicking() {
    for bad in [
        "#aéééb",
        "#ééé",
        "#+f+f+f",
        "#-1-1-1",
        "#ff00fg",
        "#ff 0ff",
        "red",
    ] {
        assert!(Rgba::parse(bad).is_err(), "{bad:?} parsed");
    }
    assert!(Rgba::parse("  ff00ff ").is_ok());
}
