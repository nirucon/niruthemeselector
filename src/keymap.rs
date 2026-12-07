//! NIRU Theme Selector's keys: one table for what a key does and for the
//! help overlay (`?`, `F1`), so the two cannot drift apart. The suite's
//! standard keys come first; the keys the selector had before keep working
//! (`Alt+Q` quits like `Ctrl+Q`). Letters type into the filter, so `?` and
//! `/` do too while the grid has the focus; `F1` and `Ctrl+F` always work.
use nirukit::keys::{Keymap, Standard};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Help,
    /// Esc: clear the filter, then close.
    Close,
    Quit,
    /// Back to the grid and its filter.
    Find,
    NextFocus,
    PrevFocus,
    /// An arrow: the card beside, above or below.
    Move,
    /// PgUp, PgDn: a page.
    Page,
    /// Home, End: the first or last theme.
    Ends,
    Enter,
    Space,
    Backspace,
    Undo,
    Apply,
    Import,
    Hide,
    Remove,
    Hidden,
    Reload,
    Style,
    Paste,
    Browse,
    Replace,
}

pub fn table() -> Keymap<K> {
    Keymap::new()
        .standard(Standard {
            help: K::Help,
            close: K::Close,
            quit: Some(K::Quit),
            close_window: None,
            find: Some(K::Find),
        })
        .bind("~Alt+Q", K::Quit, "Quit")
        .section("Themes")
        .bind(
            "Tab",
            K::NextFocus,
            "Move between cards, actions, filter chips and the wallpaper style",
        )
        .bind("Shift+Tab", K::PrevFocus, "Move back")
        .bind(
            "Left, Right, Up, Down",
            K::Move,
            "Choose a theme card (only the preview changes; typing filters)",
        )
        .bind("PgUp, PgDn", K::Page, "A page up or down")
        .bind("Home, End", K::Ends, "The first or last theme")
        .bind(
            "Enter, ~KP_Enter",
            K::Enter,
            "Apply the selected theme (or double-click a card), or press the focused control",
        )
        .bind(
            "Space",
            K::Space,
            "Press the focused control (types a space once a filter is typed)",
        )
        .bind(
            "Backspace",
            K::Backspace,
            "Delete the last letter of the filter",
        )
        .bind(
            "Ctrl+Z",
            K::Undo,
            "Re-apply the theme that was active before (15 s)",
        )
        .bind("Alt+A", K::Apply, "Apply the selected theme")
        .bind(
            "Alt+I",
            K::Import,
            "Import a theme TOML and an optional PNG wallpaper",
        )
        .bind("Alt+H", K::Hide, "Hide or show the selected theme")
        .bind("Alt+D", K::Remove, "Remove a user theme")
        .bind(
            "Alt+V",
            K::Hidden,
            "Show the hidden themes (the Hidden chip)",
        )
        .bind("Alt+R", K::Reload, "Reload the catalogue")
        .bind(
            "Alt+S",
            K::Style,
            "Wallpaper style: each theme's Art, or the NIRUX Signature photo",
        )
        .section("Import form")
        .bind("Ctrl+V, Shift+Insert", K::Paste, "Paste the clipboard")
        .bind(
            "Ctrl+B",
            K::Browse,
            "Browse for the file (Alt+H home, Alt+D Downloads)",
        )
        .bind(
            "Ctrl+R",
            K::Replace,
            "Replace a user theme with the same id",
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_table_is_sound() {
        let t = table();
        assert!(t.problems().is_empty(), "{:?}", t.problems());
        assert_eq!(t.keys_for(K::Find), "/, Ctrl+F");
        assert_eq!(t.keys_for(K::Quit), "Ctrl+Q, Ctrl+W");
    }
}
