//! Follow the desktop's active theme.
//!
//! NIRUWM and NIRUBAR share one appearance contract: the selected theme
//! supplies the palette, and `appearance.toml` may override semantic colours.
//! NIRUKIT reads it the way NIRUWM does (built-in palettes included), so the
//! window cannot look like a different desktop. Nothing here writes a theme.

use std::path::PathBuf;

/// The colours this window draws with, as X11 pixel values.
///
/// These are the five keys a NIRUX theme file defines plus one derived shade
/// for raised surfaces, so a custom theme drives the window without needing a
/// new contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub background: u32,
    pub surface: u32,
    pub foreground: u32,
    pub muted: u32,
    pub border: u32,
    /// Theme files call the highlight colour `focus`.
    pub accent: u32,
}

impl Palette {
    /// A shade just above the background, for the list and the control panel.
    ///
    /// Derived rather than themed so the window keeps working with the five
    /// keys a theme actually defines.
    /// Build a palette from canonical theme hex strings.
    pub fn from_hex(
        background: &str,
        foreground: &str,
        muted: &str,
        border: &str,
        accent: &str,
    ) -> Self {
        let parse = |value: &str| {
            u32::from_str_radix(value.trim_start_matches('#'), 16).unwrap_or(0x0f0f10)
        };
        let background = parse(background);
        Self {
            background,
            surface: Self::surface_from(background),
            foreground: parse(foreground),
            muted: parse(muted),
            border: parse(border),
            accent: parse(accent),
        }
    }

    fn surface_from(background: u32) -> u32 {
        let r = (background >> 16) & 0xff;
        let g = (background >> 8) & 0xff;
        let b = background & 0xff;
        let lift = |v: u32| (v + 10).min(255);
        (lift(r) << 16) | (lift(g) << 8) | lift(b)
    }
}

impl Palette {
    /// The Noir palette, used when no theme can be read at all. These are the
    /// values in the shipped theme file, not invented ones.
    pub fn fallback() -> Self {
        Self {
            background: 0x0f0f10,
            surface: Self::surface_from(0x0f0f10),
            foreground: 0xe5e5e5,
            muted: 0xa8a8a8,
            border: 0x2a2a2d,
            accent: 0x5a5a60,
        }
    }
}

pub fn config_dir() -> PathBuf {
    nirukit::theme::config_home().join("niruwm")
}

/// The palette of the selected theme, resolved by NIRUKIT the way NIRUWM
/// resolves it (the built-in palettes, a user theme file over them, then
/// the `[colors]` overrides of `appearance.toml`). The raised surface is
/// derived here, as before.
pub fn load() -> Palette {
    from_kit(&nirukit::theme::load(None).palette)
}

fn from_kit(p: &nirukit::theme::Palette) -> Palette {
    Palette {
        background: p.background,
        surface: Palette::surface_from(p.background),
        foreground: p.foreground,
        muted: p.muted,
        border: p.border,
        accent: p.accent,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fallback_matches_the_noir_theme() {
        let [bg, fg, muted, border, focus] = nirukit::theme::builtin_colors("niru-noir").unwrap();
        let p = Palette::fallback();
        assert_eq!(
            (p.background, p.foreground, p.muted, p.border, p.accent),
            (bg, fg, muted, border, focus)
        );
        // The surface shade is derived from the background, never a fixed
        // colour, so a light theme does not get a dark panel.
        assert_eq!(p.surface, Palette::surface_from(p.background));
    }

    #[test]
    fn a_built_in_theme_keeps_its_surface_rule() {
        let dir = std::env::temp_dir().join(format!("nts-theme-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("niruwm")).unwrap();
        std::fs::write(
            dir.join("niruwm/config.toml"),
            "theme = \"niru-carl-larsson\"\n",
        )
        .unwrap();
        let p = from_kit(&nirukit::theme::load_from(&dir, None).palette);
        assert_eq!(p.background, 0xf3ece0);
        assert_eq!(p.surface, 0xfdf6ea);
        assert_eq!(p.accent, 0xa63d2f);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
