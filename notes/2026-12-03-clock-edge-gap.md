# Clock dock edge gap matches the stats dock

Owner (2026-12-03): the clock dock sat further from the right end of the bar than the stats dock
does from the left end. Match them; every other dock moves along with even gaps.

Measured at 100% scale, bar 0,0 to 2560,56, row 28: the bar frame is 2 px at x 8 and x 2550.
- Before: left gap (frame to stats dock edge) 6 px, right gap (frame to clock edge) 10 px.
- Cause: windows-11-taskbar-styler rule 11 (NotificationCenterButton, the clock dock) had
  Margin=0,7,4,7. The 4 sat on top of the 6 every end dock gets.
- Fix: rule 11 Margin=0,7,0,7. The tray docks sit in one stack, so all of them moved right
  by 4 together; the gaps between them did not change (edge columns all +4).
- After: left 6, right 6. check-dock-align.ps1 ok. Shell kept its pid, no new crash dump.

Script: `work\2026-12-03-dock-edge-gap\apply.ps1` (elevated). Captures: before.png, after.png.
`scripts\2026-11-07-tray-clock-gap.ps1` would set 4 back but throws on the new value, so it won't.

Rollback: import `work\2026-12-03-dock-edge-gap\styler-key.bak-20261203-2018.reg`, or set rule 11
styles[0] back to Margin=0,7,4,7 and bump SettingsChangeTime.
