use std::path::{Path, PathBuf};

use calendar_tui_ui::tokens::color::Rgba;
use calendar_tui_ui::tokens::palette::Palette;
use serde::Deserialize;

use crate::config::config_dir;
use crate::error::Error;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub base: Option<Base>,
    pub calendar: Option<Calendar>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Base {
    pub background: Option<String>,
    pub foreground: Option<String>,
    pub border: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calendar {
    pub header: Option<String>,
    pub status: Option<String>,
    pub today: Option<String>,
    pub selected: Option<String>,
    pub weekend: Option<String>,
    pub other_month: Option<String>,
}

impl Theme {
    pub fn load(path: &Path) -> Result<Self, Error> {
        let raw = std::fs::read_to_string(path).map_err(|source| Error::ReadConfig {
            path: path.display().to_string(),
            source,
        })?;
        toml::from_str(&raw).map_err(|source| Error::TomlParse {
            path: path.display().to_string(),
            source,
        })
    }

    /// Loads `path` if it's there. A file the user named (`required`) must exist; the default
    /// location may be missing, which means the defaults.
    pub fn load_from(path: &Path, required: bool) -> Result<Self, Error> {
        if !required && !path.exists() {
            tracing::debug!(path = %path.display(), "no theme file, using defaults");
            return Ok(Self::default());
        }
        Self::load(path)
    }

    /// The palette: each key as written, the default palette's color where it's missing.
    pub fn resolve(&self) -> Result<Palette, Error> {
        let base = self.base.clone().unwrap_or_default();
        let calendar = self.calendar.clone().unwrap_or_default();
        let defaults = Palette::default();

        let color = |key: &str, value: Option<&str>, default: Rgba| match value {
            None => Ok(default),
            Some(value) => Rgba::parse(value).map_err(|reason| Error::InvalidColor {
                key: key.to_string(),
                value: value.to_string(),
                reason,
            }),
        };

        Ok(Palette {
            background: color(
                "base.background",
                base.background.as_deref(),
                defaults.background,
            )?,
            foreground: color(
                "base.foreground",
                base.foreground.as_deref(),
                defaults.foreground,
            )?,
            border: color("base.border", base.border.as_deref(), defaults.border)?,
            header: color(
                "calendar.header",
                calendar.header.as_deref(),
                defaults.header,
            )?,
            status: color(
                "calendar.status",
                calendar.status.as_deref(),
                defaults.status,
            )?,
            today: color("calendar.today", calendar.today.as_deref(), defaults.today)?,
            selected: color(
                "calendar.selected",
                calendar.selected.as_deref(),
                defaults.selected,
            )?,
            weekend: color(
                "calendar.weekend",
                calendar.weekend.as_deref(),
                defaults.weekend,
            )?,
            other_month: color(
                "calendar.other_month",
                calendar.other_month.as_deref(),
                defaults.other_month,
            )?,
        })
    }
}

pub fn themes_dir() -> PathBuf {
    config_dir().join("themes")
}

pub fn resolve_path(config_path: &Path, theme: &str) -> PathBuf {
    let theme_path = Path::new(theme);
    if theme_path.is_absolute() {
        return theme_path.to_path_buf();
    }

    if let Some(parent) = config_path.parent() {
        let direct = parent.join(theme);
        if direct.is_file() {
            return direct;
        }
        let under_themes = parent.join("themes").join(theme);
        if under_themes.is_file() {
            return under_themes;
        }
    }

    let xdg = themes_dir().join(theme);
    if xdg.is_file() {
        return xdg;
    }

    themes_dir().join(theme)
}

#[cfg(test)]
mod tests;
