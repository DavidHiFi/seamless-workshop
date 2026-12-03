# qBittorrent Catppuccin Mocha theme (2026-12-03)

Job folder: `D:\Agent Work\2026-12-03-qbit-rice` (src\stylesheet.qss, build.py, theme-settings.json).

## Settings changed (`%APPDATA%\qBittorrent\qBittorrent.ini`)

| Key | Old | New |
|---|---|---|
| General\CustomUIThemePath | C:\Program Files\qBittorrent\themes\fluent-dark.qbtheme | %APPDATA%\qBittorrent\themes\catppuccin-mocha.qbtheme |
| General\UseCustomUITheme | true | true |
| Style | windows11 | Fusion (windows11 paints a white focus line the theme cannot remove) |

Backup: `qBittorrent.ini.bak-20261203-2036` beside the ini.

## Change the look

Edit `theme-settings.json` (font, size, corner scale, menu radius, accent colours), then run
`rebuild-and-apply.ps1`. It waits for no open dialog and takes `coop lock qbittorrent`.

## Rollback

1. Close qBittorrent (File > Exit).
2. Copy `qBittorrent.ini.bak-20261203-2036` over `qBittorrent.ini`, or set the three keys back to the Old column.
3. Start qBittorrent.

## Not possible with a theme

Auto-fit columns already exists: right-click a column header > "Resize columns".
Ctrl+/Ctrl- zoom needs code changes in qBittorrent itself (a custom build). Until then,
`font_size` in theme-settings.json sets the text size.

## Spacing fixes (2026-12-04, 12:00 to 12:35 am)

All in `src\stylesheet.qss`. Backups `stylesheet.qss.bak-20261203-2352` (before) and `.bak-20261204-0020`.

| Problem | Fix |
|---|---|
| Search tab close X touched the tab's right edge | `CloseButton` min/max-width 32px and `QTabBar::close-button` padding-right 16px (Qt pins the button to the tab's outer edge, so the button itself carries the gap) |
| Column header text clipped at the top | `QHeaderView::section` min-height 30px, padding 0 10px |
| Seeds and Size values (0, infinity, 0.00) hugged the left edge | `qproperty-alignment: 'AlignCenter'` on `QAbstractSpinBox`. qBittorrent's own Qt ignores the left padding on the spin box text, so centring is the only thing that works live |
| Header divider lines stopped 5px short of the list's top edge | `QHeaderView` is an item view, so it inherited the list's 5px padding and 16px radius. Now `padding: 0; border-radius: 0`, plus `QTreeView, QTableView { padding-top: 0 }` |
| Sorted column lost a letter ("Seede s") | Not an overlap: with the sort arrow anchored at the right, qBittorrent's Qt blanks one character of the title (reproduced in a PySide6 bench, 11 placements tried). The arrow now sits above the title, top centre, like Explorer: `subcontrol-position: top center; top: 2px`, section `padding: 6px 10px 0 10px; min-height: 34px` |
| Search box typing-history list was pitch black with square corners outside a rounded edge | It is a bare `QListView` in its own pop-up window: Qt cannot show a see-through fill (turns black) or round corners there. `.QListView` now gets a solid base fill, square corners like the menus, a 2px surface1 edge and the lavender hover edge on rows. Checked live 2026-12-04: solid #1E1E2E fill, exact 2px #45475A edge, square corners, no black (hist3-screen.png in the job folder). Opened with ghosthand `type --route msg` (posted keys from our own scripts are blocked by Seamless Window Manager). The list opens topmost over every app; a posted Escape does not close it, `WM_CLOSE` to the pop-up window does |

Backup before these two: `src\stylesheet.qss.bak-20261204-0105`. Rollback: copy it back and run `rebuild-and-apply.ps1`.

Proof captures in the job folder: z7-spin.png, z7-tabs.png, z7-hdr.png, z10-hdr4.png (transfers), z11-hdr.png (search).
Rollback: copy `stylesheet.qss.bak-20261203-2352` over `src\stylesheet.qss`, run `rebuild-and-apply.ps1`.

## Square corners fixed (2026-12-04, 2:25 to 3 am)

| Problem | Fix |
|---|---|
| Selected transfer row showed a square blue band behind its rounded lavender frame | The band was the palette highlight (#89B4FA). `selection-background-color: transparent` on the item views, `background: none` on the item `:selected` and `:hover` rules. Backup `src\stylesheet.qss.bak-20261204-0225` |
| Tooltip, right-click menus and the search history list had square corners | A Qt style sheet cannot round a window. New part in Seamless Apps 1.1.12, "qBittorrent round pop-ups": it asks Windows to round each Qt pop-up window (class contains QWindowToolTip or QWindowPopup) and draw the grey #45475A edge on the curve. The theme draws its own 2px edge at radius 14 inside it (`menu_radius` 0 to 14 in theme-settings.json, QToolTip and the floating-list rule now use it), which keeps the edge 2px all the way round (bench: curve 2.0 against side 2.0, no dark pixels). Backups `stylesheet.qss.bak-20261204-0231`, `theme-settings.json.bak-20261204-0231` |

Rollback: copy the 0225 backups back and run `rebuild-and-apply.ps1`; turn the part off in Seamless Apps settings ("qBittorrent round pop-ups", Turn on). With the part off, set `menu_radius` back to 0 or the corners go dim.
Install runner: `work\2026-12-04-qbit-popups\install.ps1` (stage.py builds 1.1.12 from the live 1.1.11).

Live result (3:13 am): Seamless Apps 1.1.12 installed (registry 1.1.12, desktop fine after 60 s) and published (mods cd6cf2c, feed 8442cf5).
Proofs in the job folder: live-row-4x.png (selected row, no band), before-menu-corners6x.png and after-menu-corners6x.png
(right-click menu: square fill outside the curve before, round after). Menu opened with a ghosthand posted right-click
(menu shows at the cursor for about a second, closed by WM_CLOSE). A posted menu key does not open it.
Tooltip not shown live: a tooltip needs a real hover, and posted mouse moves do not raise one. It uses the same code path (class QWindowToolTip).
