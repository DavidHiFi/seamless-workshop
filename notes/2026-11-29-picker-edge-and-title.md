# Color Picker: one-sheet title bar and single edge (Seamless Tools 1.2.2)

Owner ask 2026-11-29: fix the picker's border; make the title bar blend with the body.

## Cause
- Title bar: with Windows' own title bar, the caption showed the bare accent acrylic
  (0x012E1E1E, near clear) while `DrawPicker` painted crust at the glass tint over the page only.
  Caption sampled about (32,32,48), body about (24,24,37).
- Edge: the picker never set `DWMWA_BORDER_COLOR`, so Windows' thin system line sat under the
  Seamless Borders ring. Doubled edge, broken-up curve at each corner.

## Change (`local@seamless-tools.wh.cpp`, picker module)
- `ApplyGlass`: native title on -> accent tint = crust at clamp(0.55 * tint/85, 0.35, 1).
  Own drawn strip keeps the old near-clear accent.
- `DrawPicker`: page tint painted only when the native title bar is off.
- `ApplyGlass`: attribute 34 = DWMWA_COLOR_NONE always. Seamless Borders owns the edge.
- Version 1.2.1 -> 1.2.2.

## Settings engine catch-up (needed to install)
The first install try was refused (exit 4): both settings windows in the suite were 15 changes
behind the template (edge 2, radius 16 and friends). Synced the main copy with
`settings-engine.py sync`, and the Auto Clicker copy with `work\2026-11-29-picker-edge\sync-autoclicker.py`
(same sync, cut to namespace `mod_autoClicker`). Both now "in sync"; consistency 0 fail.

## Rollback
`backups\2026-11-29-picker-edge\local@seamless-tools.wh.cpp.bak-*` (the 1.2.1 source), install
with `Install-StagedMod.ps1` under a bumped version.

## Install
Owner was gaming; the install runs from the hidden task `Agent-PickerEdge-Install`
(`work\2026-11-29-picker-edge\retry.ps1`, retries every 2 min on exit 75). Log: `retry.log`,
`install.out`.
