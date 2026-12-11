use super::{Theme, ThemeManager, ThemeRegistry, ThemeResult};
use serde_json::Value;
use std::env;
use std::io;

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

// Fragments simplify theme management and removal.
const FRAGMENT_NAME: &str = "Lutma";
const FRAGMENT_PATH: &str = "Microsoft/Windows Terminal/Fragments";

// Windows Terminal settings location.
const SETTINGS_PATH: &str =
    "Packages/Microsoft.WindowsTerminal_8wekyb3d8bbwe/LocalState/settings.json";

pub struct WindowsTerminal;

impl WindowsTerminal {
    fn resolve_settings_path() -> Option<PathBuf> {
        let path = env::var_os("LOCALAPPDATA")?;

        let settings_path = PathBuf::from(path).join(SETTINGS_PATH);

        Some(settings_path)
    }

    fn resolve_fragment_path(theme: &Theme) -> Option<PathBuf> {
        let path = env::var_os("LOCALAPPDATA")?;

        let fragment_path = PathBuf::from(path)
            .join(FRAGMENT_PATH)
            .join(FRAGMENT_NAME)
            .join(format!("{}-{}.json", theme.theme_name, theme.theme_variant));

        Some(fragment_path)
    }
}

impl ThemeManager for WindowsTerminal {
    fn add_theme(themes: &[Theme]) -> ThemeResult<()> {
        for theme in themes {
            if theme.app_port != "wt" {
                return Err("Theme is not intended for Windows Terminal".into());
            }

            let fragment_path = Self::resolve_fragment_path(theme)
                .ok_or_else(|| io::Error::other("LOCALAPPDATA not found"))?;

            let directory = fragment_path
                .parent()
                .ok_or_else(|| io::Error::other("Invalid fragment path"))?;

            let theme_data = Self::fetch_theme(theme)?;

            fs::create_dir_all(directory)?;

            let fragment = serde_json::json!({
                "schemes": [theme_data]
            });

            let content = serde_json::to_string_pretty(&fragment)?;

            fs::write(&fragment_path, content)?;
        }

        Ok(())
    }

    fn apply_theme(themes: &[Theme]) -> ThemeResult<()> {
        todo!();
    }

    fn remove_theme(themes: &[Theme]) -> ThemeResult<()> {
        todo!();
    }

    fn fetch_theme(theme: &Theme) -> ThemeResult<Value> {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()?;

        let theme_data: Value = client
            .get(&theme.port_url)
            .send()?
            .error_for_status()?
            .json()?;

        if theme_data.is_object() {
            Ok(theme_data)
        } else {
            Err("Invalid theme format".into())
        }
    }
    fn list_themes(installed_only: bool) -> ThemeResult<Vec<(Theme, bool)>> {
        let registry = ThemeRegistry::load()?;
        let mut themes = Vec::new();

        for theme in registry.themes {
            if theme.app_port != "wt" {
                continue;
            }

            let path =
                Self::resolve_fragment_path(&theme).ok_or("Failed to resolve fragment path")?;

            let installed = path.is_file();

            if !installed_only || installed {
                themes.push((theme, installed));
            }
        }

        Ok(themes)
    }
}
