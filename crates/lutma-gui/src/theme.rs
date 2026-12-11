use gpui::{Rgba, Window, WindowAppearance, rgb};
use serde::Deserialize;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
}

impl Appearance {
    pub fn from_window(window: &Window) -> Self {
        match window.appearance() {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
            _ => Self::Light,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
pub struct Color(u32);

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let hex = value
            .strip_prefix('#')
            .ok_or_else(|| format!("Invalid color: {value}"))?;

        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("Invalid color: {value}"));
        }

        u32::from_str_radix(hex, 16)
            .map(Self)
            .map_err(|error| error.to_string())
    }
}

impl Color {
    pub fn rgb(self) -> Rgba {
        rgb(self.0)
    }
}

#[derive(Clone, Copy, Deserialize)]
pub struct ColorGroup {
    pub default: Color,
    pub muted: Color,
}

#[derive(Clone, Copy, Deserialize)]
pub struct Palette {
    pub background: ColorGroup,
    pub foreground: ColorGroup,
    pub primary: ColorGroup,
    pub on_primary: Color,
    pub border: Color,
}

#[derive(Deserialize)]
pub struct Theme {
    pub name: String,
    pub light: Palette,
    pub dark: Palette,
}

impl Theme {
    pub fn load() -> Result<Self, serde_json::Error> {
        serde_json::from_str(include_str!("../assets/themes/lutma.json"))
    }

    pub fn palette(&self, appearance: Appearance) -> Palette {
        match appearance {
            Appearance::Light => self.light,
            Appearance::Dark => self.dark,
        }
    }
}
