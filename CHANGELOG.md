# Changelog

## 0.6.0 (2026-12-12)

Nirufont via NIRUKIT 0.11.0; old fonts remain the fallback. The text is
drawn in Nirufont Mono (NIRUKIT's font pattern: Nirufont Mono,
JetBrainsMono Nerd Font, JetBrains Mono, DejaVu Sans Mono) when Nirufont
is installed; without it the app looks as before. A `font_path` the user
set still wins.

- The found and not found marks of the import paths are the Nirufont check
  and cross icons, else the old marks.

## 0.5.0 (2026-12-07)

The suite's key standard and look from NIRUKIT 0.6.0 (`nirukit::keys`,
`nirukit::look`); needs NIRUKIT 0.6.0.

- `F1` (and `?` when the grid does not have the focus) opens the suite's
  help overlay with every key, drawn from the same key table the window
  dispatches from (`src/keymap.rs`), so the help and the keys cannot drift
  apart. It replaces the hand-drawn help dialog and adds the keys of the
  import form. `Esc`, `?`, `F1`, `q` or a click outside closes it (any key
  used to close the old dialog; now the arrows and PgUp/PgDn scroll it in a
  small window). Letters type into the filter, so `?` and `/` still type
  there and in the import fields.
- `Ctrl+F` (and `/` when a button, chip or the style switch has the focus)
  goes back to the grid, where typing filters. `Ctrl+W` closes the window
  like `Ctrl+Q` and `Alt+Q` (`Alt+Q` works as before; the help lists the
  standard keys).
- All earlier keys keep working: typing, `Esc`, `Tab`, `Shift+Tab`, the
  arrows, PgUp/PgDn, Home/End, `Enter`, keypad `Enter`, `Space`,
  Backspace, `Ctrl+Z`, `Alt+A`, `Alt+I`, `Alt+H`, `Alt+D`, `Alt+V`,
  `Alt+R`, `Alt+S`, `Ctrl+Q`, `Alt+Q`, and in the import form `Ctrl+V`,
  `Shift+Insert`, `Ctrl+B`, `Ctrl+R`. A key with modifiers the table does
  not list does what it did in 0.4.0 (for example `Shift+Left`,
  `Alt+Shift+A`, `Ctrl+Shift+Q`, `Ctrl+Shift+Z`, `Shift+Esc`).
- HiDPI: the window lays out in logical pixels and draws them, the
  thumbnails included, at the suite's scale (`NIRU_UI_SCALE`, `ui_scale` in
  `~/.config/niruwm/appearance.toml`, else `Xft.dpi`), and opens at its size
  times that scale. At scale 1 nothing changes: the golden images other
  than help match 0.4.0.
- Errors read "Could not apply Niru Nord: REASON" (import, remove, hide,
  the wallpaper style and reading the catalogue likewise), and "Could not
  paste: the clipboard did not answer within 1 s".

## 0.4.0

Built on [NIRUKIT](https://github.com/nirucon/nirukit), the shared X11
toolkit of the NIRUX GUI apps. The keys, the layout, the import form and
everything `niructl` does are unchanged.

- The window, the event loop, text and drawing come from NIRUKIT: its own
  theme file scanner, font loader, backing pixmap and `poll` loop are gone.
  The window is drawn tile by tile into shared memory (MIT-SHM) instead of
  one X request per rectangle and label.
- The window follows a built-in theme (Niru Nord, Niru Carl Larsson and the
  others). Earlier releases found only user theme files and drew their own
  window in Noir for every built-in theme.
- Same look: 39 golden images (13 views in three themes, from a stand-in
  for `niructl` with fixed test pictures) match 0.3.0 within anti-aliasing
  (at most 8 pixels of 851,200 differ by more than 24 levels), once the
  themes are the same.
- First frame 36.7 ms to 22.0 ms (median of 10 starts each under Xvfb, with
  the catalogue read). Memory after the first frame 6.7 to 7.6 MB: the
  1 MiB shared-memory tile counts in the window's memory now, where the
  backing pixmap lived in the X server before. Binary 2,292,224 to
  2,385,616 bytes (+4 %).
- The font `fc-match` finds is cached in `~/.cache/niruthemeselector`, so
  later starts skip it.
