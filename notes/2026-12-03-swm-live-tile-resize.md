# Seamless Windows 3.1.1: tiled neighbours follow a resize

Owner report (2026-12-03): resizing a tiled window by its edge or with Alt+right-drag left the
other tiles where they were.

## Cause

- Neighbours only moved after the button came up, on the next enforce tick, and only when the
  tick decided the change was "by hand" (button tick within 2 s and the window was the last one
  dragged). A miss there put the window back in its old tile.
- On release the drag/resize split compared edges exactly: one or two pixels of wobble on the far
  edge (DPI rounding, apps that redraw their frame) read the resize as a drag of the whole window,
  which then swapped with the tile under the cursor or snapped back.

## Change (tiling namespace)

- Live resize: while a tiled window is in an edge drag (EVENT_SYSTEM_MOVESIZESTART..END) or an
  Alt size drag (altSnapDrag::g_llDragging with a size command), a 16 ms timer on the tiling thread
  matches each edge the hand moved to the layout edge with AdjustEdge and places the other tiles
  at once. Neighbours stop at their smallest size. The dragged window lands exactly on its tile at
  release (placedFor cleared, so the enforce tick re-places it).
- Same size, or both opposite edges moved (drag onto a monitor of another scale): treated as a
  move, nothing live; the existing drop/swap on release handles it.
- Edges must move more than 4 px to count (kEdgeSlop), live and on release.
- The Alt size drag posts the tiling nudge when it starts so the live timer begins at once.

## Rollback

Previous source: `C:\ProgramData\Windhawk\ModsSource\local@seamless-window-manager.wh.cpp.bak-<stamp>`
(written by Install-StagedMod). Reinstall that file with Install-StagedMod to go back to 3.1.0.

## Outcome (1:35 pm to 1:50 pm)

- The first install was refused by the new Include * tool-mod guard (exit 8): the mod was already
  hybrid but kept helper functions named WhToolLauncher_*. Renamed them SwmPerProcess_* (no
  behaviour change), syntax check passed.
- Installed 1:42 pm: registry v3.1.1, helper restarted (pid 26568), not quarantined.
  Backup: local@seamless-window-manager-20261203-1335.wh.cpp.
- Published: mods 4dc126c, feed 9b42871.
- Live drag test not run: the owner was in a fullscreen game (coop guard hands off).

## 3.1.2: reload crashed apps (1:44 pm), fixed (2:09 pm)

- Event log 1000 at 1:44 pm: windhawk-mod.exe (3), yapfast.exe and Helium crashed in
  `local@seamless-window-manager_3_unloaded`, offset 0x609b0 = animations::TrayHideVisibilityEventProc
  (WinEvent hook, EVENT_OBJECT_SHOW).
- Cause: since the hybrid move no `WhToolHybrid_ModBeforeUninit` was defined, so the header never
  ran animations::ModBeforeUninit (sets g_unloading, joins workers, stops the WinEvent hook thread).
  The hook thread outlived the DLL; the next window show in that app called freed code. Pre-existing,
  not from the 3.1.1 resize change; 3.1.1's install was just the first reload with animations on.
- Fix: WhToolHybrid_ModAfterInit / WhToolHybrid_ModBeforeUninit forward to the per-process steps;
  animations::ModUninit runs ModBeforeUninit itself if it was skipped.
- Swap safety: before installing, scanned every readable process's thread start addresses for
  WinEventHookThread in the loaded DLL: none (animations.enabled = 0). Only Explorer's cube tray
  threads were running. 61 threads in sandboxed or elevated processes could not be read.
- Installed 3.1.2 2:00 pm, helper restart 2:09 pm (pid 21492), 60 s watch fine, no crash events
  since. Published: mods c49797c, feed 1ae560f.
- Other hybrid tool mods (Controls, Title Bars) already define WhToolHybrid_ModBeforeUninit.

## 3.3.5: windows make way while dragged (2026-12-04)

Owner report with a screenshot (12:15 am): a tile swap was not clean. The capture showed Task
Manager halfway through its glide, under the dropped music player, with the right half empty.

- Cause: a swap only happened after release, on the next enforce tick (up to 250 ms, then a
  200 ms button guard), and only then did the neighbour glide across under the dropped window.
- Change: the 16 ms live timer now also runs for moves (title bar drags and Alt move drags).
  Same size in a new place = a move. When the pointer enters another tile on the same monitor,
  that window glides into the tile the dragged one left (SwapTiles + PlaceLeaves) while the
  drag goes on. On release the dragged window lands at once (LandMove -> DropAt); a title bar
  drag lands on MOVESIZEEND so the move loop's last step can't undo it.
- Drop logic moved out of OnWindowMoved into DropAt (same behaviour, also used by LandMove).
- Built on the installed 3.3.4 (glide thread's click fix), which the repo had not caught up to.

Rollback: Install-StagedMod with the `.bak-<stamp>` copy it writes in ModsSource.

## 3.3.6: Alt+Space fades the window in (2026-12-04)

- Ask: Alt+Space (cycle stacked windows) snapped from window to window.
- Cause: the stack walk went through FocusWindow, which with the "ring"
  focus look only drew an outline. The window itself popped out from behind
  the pile with no motion.
- Change: FocusWindow takes `walk`. A walk (Alt+Space, Alt+Page Up/Down)
  always posts the zoom pulse (200 ms, 94% to 100% with a fade, played by the
  app's own copy of the mod), so the new window grows in over the old one.
  "Off" still turns it off. Ring stays for Alt+arrows and Alt+1 to 4.
  The setting description says so.
- Rollback: backup `local@seamless-window-manager-<stamp>.wh.cpp` from the
  install log, or reinstall 3.3.5 from `C:\Users\Public\swm-3.3.5.wh.cpp`.
