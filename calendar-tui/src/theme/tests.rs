use ratatui::style::Style;

use calendar_tui_ui::tokens::color::Rgba;

use super::Theme;

const EXAMPLE_THEME: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../examples/theme.toml"
));

#[test]
fn example_theme_toml_deserializes() {
    let theme: Theme = toml::from_str(EXAMPLE_THEME).expect("example theme should parse");
    let colors = theme.resolve().expect("example colors should resolve");
    assert!(colors.background.is_transparent());
    assert_eq!(
        colors.foreground,
        Rgba {
            r: 0xcd,
            g: 0xd6,
            b: 0xf4,
            a: 255
        }
    );
    assert_eq!(
        colors.border,
        Rgba {
            r: 0x45,
            g: 0x47,
            b: 0x5a,
            a: 255
        }
    );
    assert_eq!(
        colors.header,
        Rgba {
            r: 0xcb,
            g: 0xa6,
            b: 0xf7,
            a: 255
        }
    );
    assert_eq!(
        colors.status,
        Rgba {
            r: 0xa6,
            g: 0xe3,
            b: 0xa1,
            a: 255
        }
    );
    assert_eq!(
        colors.today,
        Rgba {
            r: 0xf9,
            g: 0xe2,
            b: 0xaf,
            a: 255
        }
    );
    assert_eq!(
        colors.selected,
        Rgba {
            r: 0x89,
            g: 0xb4,
            b: 0xfa,
            a: 255
        }
    );
    assert_eq!(
        colors.weekend,
        Rgba {
            r: 0xf3,
            g: 0x8b,
            b: 0xa8,
            a: 255
        }
    );
    assert_eq!(
        colors.other_month,
        Rgba {
            r: 0x6c,
            g: 0x70,
            b: 0x86,
            a: 255
        }
    );
}

#[test]
fn partial_theme_uses_defaults_for_missing_keys() {
    let theme: Theme = toml::from_str(
        r##"
[base]
foreground = "#ffffffFF"

[calendar]
weekend = "#ff0000FF"
"##,
    )
    .unwrap();
    let colors = theme.resolve().unwrap();
    assert_eq!(
        colors.foreground,
        Rgba {
            r: 255,
            g: 255,
            b: 255,
            a: 255
        }
    );
    assert_eq!(
        colors.weekend,
        Rgba {
            r: 255,
            g: 0,
            b: 0,
            a: 255
        }
    );
    assert_eq!(colors.status.r, 0xa6);
    assert_eq!(colors.other_month.r, 0x6c);
}

#[test]
fn invalid_theme_color_error_names_the_key_and_value() {
    let theme: Theme = toml::from_str("[calendar]\ntoday = \"#zz0000\"").unwrap();
    let err = theme.resolve().unwrap_err().to_string();
    assert!(err.contains("calendar.today"), "{err}");
    assert!(err.contains("#zz0000"), "{err}");
}

#[test]
fn unknown_theme_keys_are_errors_that_name_the_key() {
    for (toml, key) in [
        ("[calendar]\nweekends = \"#ff0000\"", "weekends"),
        ("[base]\nbg_colour = \"#000000\"", "bg_colour"),
        ("[colours]\ntoday = \"#ff0000\"", "colours"),
    ] {
        let err = toml::from_str::<Theme>(toml).unwrap_err().to_string();
        assert!(err.contains(key), "{key}: {err}");
    }
}
