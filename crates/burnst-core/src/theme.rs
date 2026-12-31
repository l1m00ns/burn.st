//! Built-in themes and colour utilities for the Burn.st interface.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeName {
    /// Deep navy glass with a cyan accent.
    Midnight,
    /// Near-black AMOLED surfaces with vivid violet accent.
    Amoled,
    /// Soft light theme with warm paper surfaces and coral accent.
    Paper,
    /// Muted blue-grey palette with frost-blue accent.
    Nord,
    /// Dark forest palette with lime accent.
    Moss,
}

impl ThemeName {
    pub const ALL: [ThemeName; 5] = [
        ThemeName::Midnight,
        ThemeName::Amoled,
        ThemeName::Paper,
        ThemeName::Nord,
        ThemeName::Moss,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            ThemeName::Midnight => "midnight",
            ThemeName::Amoled => "amoled",
            ThemeName::Paper => "paper",
            ThemeName::Nord => "nord",
            ThemeName::Moss => "moss",
        }
    }

    pub fn parse(s: &str) -> Option<ThemeName> {
        match s.trim().to_ascii_lowercase().as_str() {
            "midnight" | "midnight-glass" => Some(ThemeName::Midnight),
            "amoled" | "black" => Some(ThemeName::Amoled),
            "paper" | "light" => Some(ThemeName::Paper),
            "nord" => Some(ThemeName::Nord),
            "moss" | "forest" => Some(ThemeName::Moss),
            _ => None,
        }
    }
}

/// Resolved colour palette consumed by the UI layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub dark: bool,
    /// Window / toolbar background.
    pub background: String,
    /// Raised surfaces: tabs, cards, address bar.
    pub surface: String,
    /// Hover / active surface.
    pub surface_hover: String,
    pub border: String,
    pub text: String,
    pub text_muted: String,
    pub accent: String,
    pub accent_text: String,
    pub danger: String,
    pub success: String,
    pub warning: String,
    /// Corner radius in logical pixels.
    pub radius: u8,
    /// UI font family.
    pub font_family: String,
    pub font_size: f32,
    /// Whether translucency / blur is requested.
    pub translucent: bool,
}

impl Theme {
    pub fn builtin(name: ThemeName) -> Theme {
        match name {
            ThemeName::Midnight => Theme {
                name: "midnight".into(),
                dark: true,
                background: "#0d0d0f".into(),
                surface: "#151518".into(),
                surface_hover: "#1e1e22".into(),
                border: "#2b2b31".into(),
                text: "#f2efe9".into(),
                text_muted: "#98948c".into(),
                accent: "#ff6b35".into(),
                accent_text: "#1a0b04".into(),
                danger: "#ff5c5c".into(),
                success: "#57d9a3".into(),
                warning: "#f5b44a".into(),
                radius: 10,
                font_family: "IBM Plex Sans".into(),
                font_size: 14.0,
                translucent: false,
            },
            ThemeName::Amoled => Theme {
                name: "amoled".into(),
                dark: true,
                background: "#000000".into(),
                surface: "#0b0b0c".into(),
                surface_hover: "#171719".into(),
                border: "#242427".into(),
                text: "#f5f3ee".into(),
                text_muted: "#8e8b84".into(),
                accent: "#ff6b35".into(),
                accent_text: "#1a0b04".into(),
                danger: "#ff5c5c".into(),
                success: "#57d9a3".into(),
                warning: "#f5b44a".into(),
                radius: 8,
                font_family: "IBM Plex Sans".into(),
                font_size: 14.0,
                translucent: false,
            },
            ThemeName::Paper => Theme {
                name: "paper".into(),
                dark: false,
                background: "#f3efe7".into(),
                surface: "#fbf9f4".into(),
                surface_hover: "#ece6da".into(),
                border: "#dcd4c6".into(),
                text: "#1d1b17".into(),
                text_muted: "#6f685d".into(),
                accent: "#d64b2a".into(),
                accent_text: "#fff9f3".into(),
                danger: "#c0392b".into(),
                success: "#1f7a4d".into(),
                warning: "#a15c00".into(),
                radius: 10,
                font_family: "IBM Plex Sans".into(),
                font_size: 14.0,
                translucent: false,
            },
            ThemeName::Nord => Theme {
                name: "nord".into(),
                dark: true,
                background: "#242933".into(),
                surface: "#2e3440".into(),
                surface_hover: "#3a4250".into(),
                border: "#434c5e".into(),
                text: "#eceff4".into(),
                text_muted: "#a4b0c4".into(),
                accent: "#88c0d0".into(),
                accent_text: "#10262b".into(),
                danger: "#bf616a".into(),
                success: "#a3be8c".into(),
                warning: "#ebcb8b".into(),
                radius: 8,
                font_family: "IBM Plex Sans".into(),
                font_size: 14.0,
                translucent: false,
            },
            ThemeName::Moss => Theme {
                name: "moss".into(),
                dark: true,
                background: "#0c1210".into(),
                surface: "#131b18".into(),
                surface_hover: "#1d2824".into(),
                border: "#293a33".into(),
                text: "#e8f1ec".into(),
                text_muted: "#8fa69a".into(),
                accent: "#9ccf4a".into(),
                accent_text: "#10200a".into(),
                danger: "#f87171".into(),
                success: "#4ade80".into(),
                warning: "#facc15".into(),
                radius: 8,
                font_family: "IBM Plex Sans".into(),
                font_size: 14.0,
                translucent: false,
            },
        }
    }

    /// Replace the accent colour and derive a readable accent text colour.
    pub fn with_accent(mut self, accent_hex: &str) -> Theme {
        if let Some((r, g, b)) = parse_hex_color(accent_hex) {
            self.accent = format!("#{r:02x}{g:02x}{b:02x}");
            // Relative luminance decides between dark ink and white text.
            // 0.35 keeps warm highlights (ember, amber, mint) legible with dark ink.
            let luminance = (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32) / 255.0;
            self.accent_text = if luminance > 0.35 { "#170b05".into() } else { "#ffffff".into() };
        }
        self
    }
}

/// Parse `#rrggbb`, `rrggbb` or `#rgb`.
pub fn parse_hex_color(s: &str) -> Option<(u8, u8, u8)> {
    let s = s.trim().trim_start_matches('#');
    let expand = |c: u8| c * 17;
    match s.len() {
        6 => Some((
            u8::from_str_radix(&s[0..2], 16).ok()?,
            u8::from_str_radix(&s[2..4], 16).ok()?,
            u8::from_str_radix(&s[4..6], 16).ok()?,
        )),
        3 => {
            let r = u8::from_str_radix(&s[0..1], 16).ok()?;
            let g = u8::from_str_radix(&s[1..2], 16).ok()?;
            let b = u8::from_str_radix(&s[2..3], 16).ok()?;
            Some((expand(r), expand(g), expand(b)))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parsing() {
        assert_eq!(parse_hex_color("#ff8800"), Some((255, 136, 0)));
        assert_eq!(parse_hex_color("0f0"), Some((0, 255, 0)));
        assert_eq!(parse_hex_color("#12345"), None);
        assert_eq!(parse_hex_color("zzzzzz"), None);
    }

    #[test]
    fn accent_contrast() {
        let t = Theme::builtin(ThemeName::Midnight).with_accent("#ffee00");
        assert_eq!(t.accent, "#ffee00");
        assert_eq!(t.accent_text, "#170b05");
        let t = Theme::builtin(ThemeName::Midnight).with_accent("#112233");
        assert_eq!(t.accent_text, "#ffffff");
    }
}
