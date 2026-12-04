# Halo Launcher icons riced (2026-12-04)

- Result icons: `work\2026-11-11-halo-launcher\engine\Set-HaloImages.py --results` now covers 124 files: every Flow plugin picture Halo shows, the status pictures (error, warning, question, info, ok, cancel, open, plugin, theme, update, user, link, image, keyboard, colour), and the Settings app's cached shell icon (`iconcache\r-8c07183fd355b765.ico`, the stock grey gear).
- Style: Segoe Fluent glyph in the blue to mauve gradient on a clear background (no plate).
- Fix: the launcher keeps some pictures open, so a rename-over fails with access denied; the script now writes those in place.
- Originals: each file has a `.flow-original` beside it. Rollback: `Set-HaloImages.py --rollback-results`.
- Left as stock on purpose: brand logos (search sites), the first-run wizard art, `loading.png`.
- Bar magnifier: Halo Launcher 0.6.33 draws it with the house gradient instead of grey `#9399B2`. Staged `C:\Users\Public\halo-launcher-0.6.33.wh.cpp`; rollback: reinstall 0.6.32 from the Windhawk backup.

## Later the same evening (8:30 pm)

- Built-in System Commands all showed one padlock (the engine gave every row the Sys
  plugin's own picture). The engine (`H:\System Configuration\work\2026-11-30-halo-engine-rs`,
  `src\native_plugins.rs`) now gives each command its own riced picture from the Sys plugin's
  Images folder: shutdown, restart, sleep, lock, close, settings gear, recycle bin.
  Live engine backup: `halo_engine.dll.bak-20261204-2005`. Rollback: launcher off, copy the
  backup over `halo_engine.dll`, launcher on.
- 0.6.34: the AI robot beside the magnifier is in the blue to mauve gradient at rest too
  (it was grey until hover). Hover still lights the ring. Installed 8:26 pm, 60 s watch fine.
  Test PC skipped on the owner's order; recorded in quarantine.json (backup .bak-20261204-2025).
- Left as is: the "Recycle Bin.lnk" Start shortcut keeps its own red app icon (app icons stay real).
- Proof: work\2026-12-04-halo-search-icons\sys-sheet.png, magnifier-4x.png, robot-4x.png.
