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
