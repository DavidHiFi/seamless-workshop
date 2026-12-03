# Enhanced Styler 2.2.41: menus animate both ways, dark hover row

Owner ask (2026-12-03): menus snap shut with no close animation; the right-click menu hover row is far too light.

## Changed (2.2.40 -> 2.2.41)
- Drop-downs and selects: old 1 ms animation kill removed. Now fade + 6px slide, open 160 ms ease-out, close 120 ms ease-in (from Motion speed via --wh-in / --wh-out). Still under reduced motion or animations off.
- Right-click menu (#wh-ctx): close adds `.out`, plays the fade-out, removes on animationend (timer fallback).
- Right-click hover row: was solid #313244 with full gradient edge; now faint blue-to-mauve tint over #181825 with a softer edge. Divider #313244 -> #262637.
- Tooltip (#wh-tip): fade + 4px slide both ways.
- Audit: modals, popovers, antd tooltips and notifications already kept their own leave animations; the Workshop box already animated both ways.

## Proof (live, debug port)
- Right-click menu: open 160 ms, close 120 ms, removed after animationend (~131 ms).
- Settings language drop-down: open 160 ms, close 120 ms, then hidden.
- Hover row computes to the dark tint (capture work\2026-12-03-styler-menu-motion\ctx-hover.png).
- Install log: registry v2.2.41, cli exit 0, desktop fine 60 s after load. Published (davids-windhawk-mods 30f2000).

## Rollback
Reinstall backup `local@windhawk-enhanced-styler-20261203-1338.wh.cpp` (2.2.40) through scripts\Install-StagedMod.ps1.

Rule added to AGENTS.md (menus animate both ways, dark hover rows).
