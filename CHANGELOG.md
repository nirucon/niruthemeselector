# Changelog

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
