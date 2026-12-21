use calendar_tui_core::date::WeekStart;
use calendar_tui_core::navigation::Mode;
use calendar_tui_ui::tokens::palette::Palette;

use crate::config::Config;
use crate::settings::Settings;
use crate::theme::Theme;

const EXAMPLE_CONFIG: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/config.toml"
));
const EXAMPLE_THEME: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/theme.toml"
));

#[test]
fn settings_from_examples() {
    let config: Config = toml::from_str(EXAMPLE_CONFIG).unwrap();
    let theme: Theme = toml::from_str(EXAMPLE_THEME).unwrap();
    let settings = Settings::resolve(&config, &theme).unwrap();
    assert!(settings.show_week_numbers);
    assert_eq!(settings.week_start, WeekStart::Monday);
    assert_eq!(settings.date_format, "%a, %d %b %Y");
    assert_eq!(settings.month_year_format, "%B %Y");
    assert_eq!(settings.default_mode, Mode::Year);
}

#[test]
fn no_config_and_no_theme_mean_the_defaults() {
    let settings = Settings::resolve(&Config::default(), &Theme::default()).unwrap();
    assert_eq!(settings.week_start, WeekStart::Monday);
    assert!(!settings.show_week_numbers);
    assert_eq!(settings.default_mode, Mode::Year);
    assert_eq!(settings.palette, Palette::default());
}

#[test]
fn sunday_week_start_from_config() {
    let config: Config = toml::from_str("[calendar]\nweek_start = \"sunday\"\n").unwrap();
    let settings = Settings::resolve(&config, &Theme::default()).unwrap();
    assert_eq!(settings.week_start, WeekStart::Sunday);
}

#[test]
fn an_invalid_theme_color_is_an_error() {
    let theme: Theme = toml::from_str("[calendar]\ntoday = \"#zz0000\"").unwrap();
    assert!(Settings::resolve(&Config::default(), &theme).is_err());
}
