# 2026-11-26 Top bar: dock-matched pills, one window title, clock blend

Owner: the new docks (Focus, Notes, window title) are filled differently from the others; why are
there two window titles (middle and right); clock on the far right should use Mocha blue plus a
gradient, look smoother and fit cleanly in its dock.

## Causes

- The three new pills (Seamless Taskbar 0.4.66, module widgets-D) used their own look: solid
  #181825, 1 px #585B70 edge, radius 8, 6 px apart. Every other dock is the house island: frosted
  #1E1E2E (acrylic, 0.85 tint, solid fallback), 2 px #45475A at 0.9, radius 10, 4 px apart.
- Two titles: Seamless Dock draws the centred title pill; Seamless Taskbar's `wintitle` module
  (switched on with the other two widgets) drew a second one by the tray. The centred one is also
  up to 720 px wide and knew nothing of the tray, so long titles ran over the Focus pill.
- Clock: flat #89B4FA pills with black text, a white outlined month, the unit in a circle that
  read as a copyright sign, and 2 px clear top and bottom inside the dock.

## Changes

| Mod | Version | Change |
|---|---|---|
| local@seamless-taskbar | 0.4.67 | Focus, Notes, Title pills use the house dock fill, edge, radius and gap |
| | | publishes the tray group's screen left as window property `SeamlessTrayLeft` on the taskbar |
| | | clock: new setting `clock.accentColor2` (default #CBA6F7); day pill and bubble blend blue to mauve, month edge and weather icon too, dark Mocha text on the pills, unit shown as a degree sign, pill height 1.1 x font (3 px clear) |
| | | `wintitle` description says Seamless Dock already shows the title |
| local@seamless-dock | 0.3.18 | title pill: fill #1E1E2E at 0.92, edge #45475A at 0.9, radius 10; width capped so it stays 8 px short of the tray group; refits when the group changes |

Settings (owner's key, backup `work\2026-11-26-taskbar-docks\taskbar-key.bak-20261126-2054.reg`):

| Value | Old | New |
|---|---|---|
| wintitle.moduleOn | 1 | 0 |
| clock.accentColor2 | (none) | #CBA6F7 |

Staged sources with `.base` hashes: `work\2026-11-26-taskbar-docks\stage\`. Patches:
`patch-pills.py`, `patch-clock.py`, `patch-trayleft.py`, `patch-dock.py`. Install: `install.ps1`.

## Status (2026-11-27)

- Seamless Dock 0.3.18 is installed and published (repo commit 80a95fe). Its title pill was
  compared with an icon dock: fills were 31,31,47 and 30,30,50, and both edges were 66,68,87.
  The 6x corners matched (`work\2026-11-26-taskbar-docks\proof\dock-live\`).
- The 0.4.67 test PC run passed: the mod loaded, DWM stayed at 0%, Explorer stayed stable, and
  there were no crash or hang reports. Quarantine records `testPcPassed` for 0.4.67. The install
  then stopped because both taskbar settings windows were behind the current template. The live
  taskbar is still 0.4.66. Logs: `D:\Agent Work\taskbar-0467-testpc\chain.out` and `driver.out`.
- Prepared 0.4.68 by syncing the main taskbar settings window and the AI usage copy. Both passed
  `settings-engine.py check --staged` after updating the AI usage copy's template hashes. The
  source is still a temporary file on D:, not compiled, installed, or tested.
- 0.4.68 also takes the gap fix from the title bar thread: each Focus, Notes and Title pill
  has Margin {4,0,0,0} (was {0,0,4,0}) and the widgets box has {0,0,0,0} (was {0,0,4,0}), so
  the gap to the AI usage dock drops from 12 to 4. The settings check still passes. Needs a
  live measurement after install.
- The right-hand duplicate title is gone on live 0.4.66 because `wintitle.moduleOn` is off.
  The clock's new gradient and fit still need a live check.
- 2:17 am: 0.4.68 staged (0.4.67 stage kept as `.bak-0467-*`) and compiled clean at a capped
  CPU share. A hidden one-shot task (`Agent taskbar 0.4.68 test and install`, kit in
  `D:\Agent Work\taskbar-0468-testpc\`) waits until the owner stops playing, then runs the test
  PC, records the pass and installs. Log: `chain.out` there.
- 0.4.68 passed the test PC and is live and published (mods f89399c, feed cb3e97a). Live
  captures (`proof\after-0468\`): the clock day pill and bubble blend blue to mauve, and the
  Focus, Notes and Title pills match the other docks. `check-dock-align.ps1` reports ok, with
  rows 14 to 47 and a height of 34.
- The gap between the battery dock and the clock dock was 3 px. It is fixed through the taskbar
  styler by changing `controlStyles[56].styles[6]` (StackPanel#LogitechBatteryTray) from
  `Margin=4,0,-1,0` to `Margin=4,0,0,0`. The change was written elevated under the engine lock,
  and Explorer did not restart (pid 37476). Every gap between docks now measures 4 px
  (`proof\after-0469-gap\top-right.png`). To roll back, import
  `work\2026-11-26-taskbar-docks\styler-key.bak-20261127-0622.reg`.
- The live clock showed the degree sign twice ("14° °C"). The weather code added it to the number,
  and the unit badge draws it again. 0.4.69 keeps only the number
  (`state.temperature = std::to_wstring(weather.temperature)`), and the badge still draws "°C".
  The quarantine refused the first install, so 0.4.69 went through the test PC (kit
  `D:\Agent Work\taskbar-0469-testpc\`). It loaded with DWM at 0% and no crash or hang reports,
  so quarantine.json records `testPcPassed` 0.4.69.
- 7:02 am: 0.4.69 is installed and published (mods 3b1000f, feed 6930b34). It ran 60 s with
  the desktop fine, and the dock line-up check is ok. The live clock reads "14°C" with one
  degree sign (`proof\after-0469\clock-4x.png`). The library preset now holds the styler
  margin change (ece1f3e).

## Rollback

Import the `.reg` backup, and reinstall 0.4.66 / 0.3.17 from the Windhawk backups that
`Install-StagedMod.ps1` keeps. Turning `clock.accentColor2` empty brings back one solid colour.
