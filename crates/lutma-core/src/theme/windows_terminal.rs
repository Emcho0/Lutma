use super::{Theme, ThemeManager, ThemeRegistry, ThemeResult};
use serde_json::Value;
use std::env;
use std::io;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tempfile::NamedTempFile;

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

    fn resolve_scheme_name(fragment_path: &Path) -> ThemeResult<String> {
        let fragment: Value = serde_json::from_str(&fs::read_to_string(fragment_path)?)?;

        if !fragment.is_object() {
            return Err("Invalid theme fragment".into());
        }

        let schemes = fragment
            .get("schemes")
            .and_then(Value::as_array)
            .filter(|schemes| !schemes.is_empty())
            .ok_or("Invalid theme fragment")?;

        let scheme = schemes[0].as_object().ok_or("Invalid theme scheme")?;

        let scheme_name = scheme
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
            .ok_or("Invalid scheme name")?;

        Ok(scheme_name.to_owned())
    }

    fn resolve_profile_defaults(
        settings: &mut Value,
    ) -> ThemeResult<&mut serde_json::Map<String, Value>> {
        let settings = settings.as_object_mut().ok_or("Invalid settings format")?;

        let profiles = settings
            .entry("profiles")
            .or_insert_with(|| serde_json::json!({}))
            .as_object_mut()
            .ok_or("Invalid profiles format")?;

        let defaults = profiles
            .entry("defaults")
            .or_insert_with(|| serde_json::json!({}))
            .as_object_mut()
            .ok_or("Invalid profile defaults")?;

        Ok(defaults)
    }

    fn write_settings(settings_path: &Path, settings: &Value) -> ThemeResult<()> {
        let directory = settings_path
            .parent()
            .ok_or_else(|| io::Error::other("Invalid settings path"))?;

        // Back up the original configuration.
        fs::copy(settings_path, settings_path.with_extension("json.bak"))?;

        // Safely replace the configuration file.
        let mut temp_file = NamedTempFile::new_in(directory)?;

        serde_json::to_writer_pretty(&mut temp_file, settings)?;

        temp_file.as_file().sync_all()?;
        temp_file.persist(settings_path)?;

        Ok(())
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
        for theme in themes {
            if theme.app_port != "wt" {
                return Err("Theme is not intended for Windows Terminal".into());
            }

            let fragment_path = Self::resolve_fragment_path(theme)
                .ok_or_else(|| io::Error::other("LOCALAPPDATA not found"))?;

            if !fragment_path.is_file() {
                return Err("Theme must be added before applying it".into());
            }

            let scheme_name = Self::resolve_scheme_name(&fragment_path)?;

            let settings_path = Self::resolve_settings_path()
                .ok_or_else(|| io::Error::other("LOCALAPPDATA not found"))?;

            let mut settings: Value = serde_json::from_str(&fs::read_to_string(&settings_path)?)?;

            let defaults = Self::resolve_profile_defaults(&mut settings)?;

            defaults.insert("colorScheme".to_owned(), Value::String(scheme_name));

            Self::write_settings(&settings_path, &settings)?;
        }

        Ok(())
    }

    fn remove_theme(themes: &[Theme]) -> ThemeResult<()> {
        for theme in themes {
            if theme.app_port != "wt" {
                return Err("Theme is not intended for Windows Terminal".into());
            }

            let fragment_path = Self::resolve_fragment_path(theme)
                .ok_or_else(|| io::Error::other("LOCALAPPDATA not found"))?;

            if !fragment_path.is_file() {
                return Err("Theme is not installed".into());
            }

            let scheme_name = Self::resolve_scheme_name(&fragment_path)?;

            let settings_path = Self::resolve_settings_path()
                .ok_or_else(|| io::Error::other("LOCALAPPDATA not found"))?;

            let mut settings: Value = serde_json::from_str(&fs::read_to_string(&settings_path)?)?;

            let defaults = Self::resolve_profile_defaults(&mut settings)?;

            // Switch to Campbell if the theme is currently in use.
            if defaults.get("colorScheme").and_then(Value::as_str) == Some(scheme_name.as_str()) {
                defaults.insert(
                    "colorScheme".to_owned(),
                    Value::String("Campbell".to_owned()),
                );

                Self::write_settings(&settings_path, &settings)?;
            }

            // Remove the installed theme fragment.
            fs::remove_file(&fragment_path)?;
        }

        Ok(())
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
