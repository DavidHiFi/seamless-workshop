# Jagged border while dragging (Seamless Wobbly Windows 1.2.25)

Owner, 2026-12-06: dragging an Explorer window showed a broken, dotted, aliased
border around the bending copy.

## Cause

- Seamless Borders was merged into Seamless Tools 1.4.0 (settings now `borders.*`,
  switched by `borders.enabled`).
- The wobble still asked for `local@seamless-borders`. That id is gone, so
  `bordersOn` was always false: the ring was not baked into the drag copy and the
  40 ms wait for the real ring strips to hide was skipped.
- The real ring strips (and the live blur picking them up) showed around and under
  the bending copy as on/off dotted pixels.

## Change

- New `FindBorders()` / `BordersKey`: use Seamless Tools with the `borders.` prefix when
  Tools is on and `borders.enabled` != 0, else the old stand-alone mod, else no ring.
- Used for `bordersOn`, `ReadRingSpec` and the exclude list (`borders.exclude[%d]`).
- Readme line and "What's new in 1.2.25".
- Old value: 1.2.24 (sha256 D6484C10...0A62). New value: 1.2.25.

## Files

- Backup of 1.2.24 and the new source: `work\2026-12-06-wobble-edge\`.
- Patch script: `work\2026-12-06-wobble-edge\patch.py`.

## Rollback

Stage the 1.2.24 backup as 1.2.26 (bump `@version`) and install it with
`scripts\Install-StagedMod.ps1 -Id local@seamless-wobbly-windows`.

## Rule added

AGENTS.md: after a merge, grep every live mod for the old id and setting names.
No other live mod reads `local@seamless-borders`.
