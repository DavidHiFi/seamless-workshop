# Open and Save window matches File Explorer (Seamless Controls 2.0.20 to 2.0.24)

Owner asked (2026-12-06) for the Open and Save window to look and work like his File Explorer.
Test PC skipped on his order; each version is listed in quarantine.json with that note.

## What changed
- 2.0.21: the address box takes the room, the search box keeps about a quarter, so the whole
  path shows. One rounded dock with the house edge wraps Hide Folders, Save and Cancel.
- 2.0.22: the current folder's pill hugs its text.
- 2.0.23: File Explorer's command bar between the top bar and the panes: New (menu), Cut,
  Copy, Paste, Rename, Share, Pin, Delete, Sort (menu), View (menu), See more (Select all,
  Select none, Invert, Properties). Each runs the shell's own command on the window's folder
  and selection. Buttons grey out when they can't act (checked every 0.4 s), hover with the
  gradient pill edge, tooltips on each.
  How: the panes' host (DUIViewWndClassName under the dialog) is subclassed; its
  WM_WINDOWPOSCHANGING keeps its bottom and moves its top down by the bar's height plus 8.
  The bar is drawn on the dialog itself in FooterProc. Unload puts the host back.
- 2.0.24: See more always keeps its slot; buttons that don't fit drop from the right.
- 2.0.25: File Explorer's status row on the button row: an item count pill ("7 items",
  plus the selected count) after Hide Folders, and a Details / Large icons pill left of
  Open/Save. The current view's glyph is bright, the other quiet; hover gets the gradient edge.
  See more now lists the bar buttons that had no room (View, Sort...) at the top.
  Label font fix: a partial repaint narrowed the memory DC's clip box, so the font swap judged
  "File name:" too wide and fell back to Segoe UI over the earlier paint (garbled "Save as
  type:"). VisibleBox now bounds a memory DC by its bitmap, not its clip box.

## Left as File Explorer does it
- Sideways scrollbar and a cut-off "Date modified" in the narrow window: the columns are wider
  than the list, same as Explorer at that width.
- Sort arrow at the top centre of the column header: Windows 11 Explorer does the same.

## Not done
- Explorer's trailing arrow after the last folder in the path.
- Explorer's Preview button (the dialog has no preview pane toggle).
- Explorer's swap button in the status row (its job in the owner's Explorer is not known).
- Extra padding in the current-folder pill: 2.0.10 removed it because it squeezed the path to "...".

## Rollback
Staged file backup: `work\2026-11-24-mod-suites\look\dialog207-sync\local@seamless-controls.wh.cpp.bak-2022`
(2.0.22). Install it with install-dialog209.ps1 after repinning the base hash.

## 2.0.26 and 2.0.27 (2026-12-07)

- 2.0.26 was a temporary trace of every label draw. It showed the cause of the garbled
  "Save as type:": the window repaints once more about a second after opening from a hidden
  helper window that is not one of the dialog's own windows, so the font gate was shut and
  that paint came back in Segoe UI on top of the FiraCode one.
- 2.0.27: while an Open or Save window is open on a thread, a draw into a memory DC (or into
  one of that window's own windows) counts as dialog time. Trace removed. Capture
  `after2027\dialog.png`: both labels and every file name in FiraCode, clean.
- Known side effect: while the window is open, the owner app's own buffered repaints on the
  same thread could also take the house font. The owner is disabled behind the modal window,
  so this is rare.

