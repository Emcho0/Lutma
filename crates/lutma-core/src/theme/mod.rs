use serde::{Deserialize, Serialize};
use std::error::Error;
const REGISTRY: &str = include_str!("ports.toml");

// Restrict Windows Terminal support to Windows.
#[cfg(target_os = "windows")]
pub mod windows_terminal;
#[derive(Serialize, Deserialize)]
pub struct Theme {
    theme_name: String,
    theme_variant: String,
    app_port: String,
    app_name: String,
    app_type: String,
    port_url: String,
}

#[derive(Deserialize)]
pub struct ThemeRegistry {
    themes: Vec<Theme>,
}
impl ThemeRegistry {
    pub fn load() -> ThemeResult<Self> {
        Ok(toml::from_str(REGISTRY)?)
    }

    pub fn find(&self, app: &str, selector: &str) -> Option<&Theme> {
        let selector = selector.replace(':', "-");

        self.themes
            .iter()
            .find(|theme| theme.app_port == app && theme.id() == selector)
    }
}
impl Theme {
    pub fn new(
        theme_name: String,
        theme_variant: String,
        app_port: String,
        app_name: String,
        app_type: String,
        port_url: String,
    ) -> Self {
        Self {
            theme_name,
            theme_variant,
            app_port,
            app_name,
            app_type,
            port_url,
        }
    }
    pub fn id(&self) -> String {
        format!("{}-{}", self.theme_name, self.theme_variant)
    }
    /// Returns the theme name and variant as a display name.
    pub fn display_name(&self) -> String {
        format!("{} {}", self.theme_name, self.theme_variant)
    }

    pub fn app_name(&self) -> &str {
        &self.app_name
    }

    pub fn app_port(&self) -> &str {
        &self.app_port
    }
}

pub type ThemeResult<T> = Result<T, Box<dyn Error>>;

pub trait ThemeManager {
    fn add_theme(themes: &[Theme]) -> ThemeResult<()>;
    fn apply_theme(themes: &[Theme]) -> ThemeResult<()>;
    fn remove_theme(themes: &[Theme]) -> ThemeResult<()>;
    fn fetch_theme(theme: &Theme) -> ThemeResult<serde_json::Value>;
    fn list_themes(installed_only: bool) -> ThemeResult<Vec<(Theme, bool)>>;
}
