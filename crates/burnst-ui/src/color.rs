//! Colour helpers and layered surface tokens shared by every Burn.st widget.

use burnst_core::{parse_hex_color, Theme};
use egui::Color32;

/// Convert `#rrggbb` (or `#rgb`) into an opaque egui colour.
pub fn hex(hex: &str, fallback: Color32) -> Color32 {
    match parse_hex_color(hex) {
        Some((r, g, b)) => Color32::from_rgb(r, g, b),
        None => fallback,
    }
}

/// Same colour with an explicit alpha channel.
pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// Blend `top` over `bottom` at `t` (0..=1).
pub fn mix(bottom: Color32, top: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(
        lerp(bottom.r(), top.r()),
        lerp(bottom.g(), top.g()),
        lerp(bottom.b(), top.b()),
        lerp(bottom.a(), top.a()),
    )
}

/// Convert a colour to packed Win32 COLORREF (`0x00BBGGRR`).
pub fn to_colorref(c: Color32) -> u32 {
    (c.r() as u32) | ((c.g() as u32) << 8) | ((c.b() as u32) << 16)
}

/// Resolved palette for the current frame, derived from a [`Theme`].
#[derive(Debug, Clone)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub danger: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub radius: f32,
    pub translucent: bool,
}

impl Palette {
    pub fn from_theme(theme: &Theme) -> Self {
        let dark = theme.dark;
        let fallback = if dark { Color32::from_rgb(13, 13, 15) } else { Color32::WHITE };
        Self {
            dark,
            bg: hex(&theme.background, fallback),
            surface: hex(&theme.surface, fallback),
            surface_hover: hex(&theme.surface_hover, fallback),
            border: hex(&theme.border, Color32::from_gray(60)),
            text: hex(&theme.text, Color32::WHITE),
            text_muted: hex(&theme.text_muted, Color32::GRAY),
            accent: hex(&theme.accent, Color32::from_rgb(255, 107, 53)),
            accent_text: hex(&theme.accent_text, Color32::BLACK),
            danger: hex(&theme.danger, Color32::from_rgb(255, 92, 92)),
            success: hex(&theme.success, Color32::from_rgb(87, 217, 163)),
            warning: hex(&theme.warning, Color32::from_rgb(245, 180, 74)),
            radius: theme.radius as f32,
            translucent: theme.translucent,
        }
    }

    /// Deep outer chrome frame behind tabs, omnibox and floating cards.
    pub fn chrome_bg(&self) -> Color32 {
        if self.dark {
            mix(self.bg, Color32::BLACK, 0.22)
        } else {
            mix(self.bg, self.border, 0.16)
        }
    }

    /// Active floating tab surface.
    pub fn tab_active(&self) -> Color32 {
        if self.dark {
            mix(self.surface, Color32::WHITE, 0.045)
        } else {
            Color32::WHITE
        }
    }

    /// Subtle elevated card surface.
    pub fn card(&self) -> Color32 {
        if self.dark {
            mix(self.bg, self.surface, 0.94)
        } else {
            Color32::WHITE
        }
    }

    /// Omnibox recessed capsule fill.
    pub fn omnibox_bg(&self) -> Color32 {
        if self.dark {
            mix(self.surface, self.bg, 0.38)
        } else {
            Color32::WHITE
        }
    }

    /// Background used for inputs and segmented controls.
    pub fn well(&self) -> Color32 {
        if self.dark {
            mix(self.bg, Color32::BLACK, 0.24)
        } else {
            mix(self.surface, self.bg, 0.72)
        }
    }

    /// Hairline separator / card stroke.
    pub fn separator(&self) -> Color32 {
        if self.dark {
            with_alpha(mix(self.border, Color32::WHITE, 0.08), 165)
        } else {
            with_alpha(self.border, 210)
        }
    }

    /// Subtle top specular rim highlight for floating pills and cards.
    pub fn sheen(&self) -> Color32 {
        if self.dark {
            with_alpha(Color32::WHITE, 10)
        } else {
            with_alpha(Color32::WHITE, 190)
        }
    }

    /// Outer window border hairline (drawn when unmaximized).
    pub fn window_border(&self) -> Color32 {
        if self.dark {
            with_alpha(mix(self.border, self.accent, 0.18), 180)
        } else {
            with_alpha(self.border, 230)
        }
    }

    /// Soft accent wash for selected items.
    pub fn accent_soft(&self) -> Color32 {
        with_alpha(self.accent, if self.dark { 36 } else { 28 })
    }

    /// Subtle outer focus glow around the omnibox and primary actions.
    pub fn accent_glow(&self) -> Color32 {
        with_alpha(self.accent, if self.dark { 48 } else { 36 })
    }

    /// Crisp crimson hover background for the window close button.
    pub fn close_hover(&self) -> Color32 {
        Color32::from_rgb(232, 37, 62)
    }

    /// Radius clamped sensibly for controls that follow the user theme setting.
    pub fn ctrl_radius(&self, max: f32) -> u8 {
        self.radius.clamp(4.0, max).round() as u8
    }
}

/// Pick a stable, pleasant colour for a host (used for favicon placeholders).
pub fn host_color(host: &str, dark: bool) -> Color32 {
    const HUES: [(u8, u8, u8); 8] = [
        (255, 107, 53),
        (245, 180, 74),
        (87, 217, 163),
        (90, 169, 230),
        (167, 139, 250),
        (255, 107, 138),
        (183, 214, 90),
        (217, 210, 195),
    ];
    let mut hash: u32 = 2166136261;
    for b in host.bytes() {
        hash ^= b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    let (r, g, b) = HUES[(hash as usize) % HUES.len()];
    if dark {
        Color32::from_rgb(r, g, b)
    } else {
        mix(Color32::from_rgb(r, g, b), Color32::BLACK, 0.18)
    }
}

