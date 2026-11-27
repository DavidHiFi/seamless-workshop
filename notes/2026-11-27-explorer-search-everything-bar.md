# Seamless Explorer Search 2.2.0 — Everything in File Explorer's Search Box

- **Date:** 2026-11-27
- **Mod:** `local@seamless-explorer-search` (`2.1.4` -> `2.2.0`)
- **Backup:** `H:\Windhawk Configuration\backups\2026-11-27\seamless-explorer-search\` (`local@seamless-explorer-search.wh.cpp.bak`, `mod-key.reg`)
- **Settings script:** `H:\Windhawk Configuration\scripts\2026-11-27-explorer-search-2.2.0-settings.ps1` (`-Audit`, `-Install`, `-Rollback`)
- **Public repo:** pushed `354820c` (mod) and `67f6cf4` (feed)

## What changed

1. **File Explorer's search box restored and styled** (`local@seamless-explorer`, `styler.controlStyles[8,9,55,56]`): unhidden at the top right, Catppuccin Mocha `#4B11111B` fill, 2 px `#64585B70` edge, blue-to-mauve gradient on hover, `#89B4FA` on focus, radius 12, `FiraCode Nerd Font`, Mocha subtext placeholder.
2. **Search box hooked inside `explorer.exe`** (`namespace inapp` in `local@seamless-explorer-search` 2.2.0):
   - Sets placeholder text to `"Search with Everything"` when Everything is selected and running.
   - Typing in the search box hands the query to the Everything search pop-up and clears Explorer's text so Windows Search never starts.
   - Clicking the search box is caught by the tool's `WH_MOUSE_LL` watch and verified off-thread with UI Automation (`FileExplorerSearchBox` / `"Search with Everything"`), opening the pop-up for that window.
   - `Ctrl+E`, `Ctrl+F`, and `F3` focus the search box and open the Everything search pop-up.
   - Switching **Search engine** to **Windows Search** restores native placeholder text and Windows Search behavior.
3. **Typing in folders and Open/Save dialogs**: `typeToSearch` and `searchKeys` now default to off (`0`), restoring Windows' jump-to-first-letter behavior. `popupHotkey` defaults to `Ctrl+Shift+F`.
4. **Settings engine synced**: synced with Seamless Launchpad's settings template (`settings-engine.py check` -> `in sync`; `mod-consistency.py check` -> `0 fail, 0 warn`).
5. **Open/close animation**: fade and 8 DIP slide following the shared Motion speed (`HKCU\Software\DavidHiFi\Motion`).

## Verification

- **Test PC (run 10 on `ready-windhawk2`):** 8/8 cases PASS (`start`, `click`, `typed` with `C:\work\files\banana.txt` first from Everything, `letter` selecting `cherry`, `hotkey`, `free`, `ctrle`, `windows`), 0 errors, 0 crashes, 0 dumps, 0 MB soak growth.
- **Live install on Warden:** `Install-StagedMod.ps1` exit 0, tool PID `39972` running, 60 s desktop watch clean, settings written elevated and read back (`searchEngine=everything`, `typeToSearch=0`, `searchKeys=0`, `popupHotkey=Ctrl+Shift+F`, `animationSpeed=global`).

## Rollback

- Restore settings: `powershell -NoProfile -ExecutionPolicy Bypass -File "H:\Windhawk Configuration\scripts\2026-11-27-explorer-search-2.2.0-settings.ps1" -Rollback` (elevated).
- Restore 2.1.4 source: reinstall `H:\Windhawk Configuration\backups\2026-11-27\seamless-explorer-search\local@seamless-explorer-search.wh.cpp.bak` via `scripts\Install-StagedMod.ps1`.

## 2.2.1 (2026-11-28): corners and code sweep

Changes from 2.2.0:
- Dark square strip outside the rounded pop-up fixed: the pop-up gets a resize frame (hidden: no non-client area, every hit is client) so the frosted fill follows Windows' own rounding.
- Everything reply reader is strictly bounded (32 MiB cap, bad replies dropped, the waiting id cleared on every exit).
- Thread shutdowns wait until the thread really ends; icon handles freed on exit.
- Icon lookups no longer touch the disk; the bitmap cache is capped at 128 and cleared when the drawing surface or DPI changes.
- Settings window opens through one guarded path (no double window, no leaked thread handle).

Verification:
- Test PC run (6:31 to 6:53 am): PASS, 0 compile warnings, 9 cases pass, 0 errors, 0 crashes, 0 dumps, soak memory flat (Explorer -1 MB, tool 0 MB). The VM has no window rounding, so corners were checked live.
- Live install on Warden: v2.2.1 in the registry, 60 s desktop watch clean.
- Live corners (7:07 am, pop-up opened by its message channel, screen grab, 4x crops): all four corners round, outside pixels match the desktop. Proof in `D:\Agent Work\2026-11-28-explorer-search-2.2.1\results\live-popup.png` and `live-corners-grid.png`.
- Publish: blocked at install time because the shared `davids-windhawk-mods` clone was left on `fix/styler-workshop-integrity-and-unload` with another thread's uncommitted Enhanced Styler edits. A waiter publishes when the clone is back on main (log: `D:\Agent Work\2026-11-28-explorer-search-2.2.1\publish-wait.log`). Request posted on the coop board.

Rollback to 2.2.0: reinstall `C:\ProgramData\Windhawk\ModsSource\local@seamless-explorer-search-20261128-0658.wh.cpp` with `scripts\Install-StagedMod.ps1`.
