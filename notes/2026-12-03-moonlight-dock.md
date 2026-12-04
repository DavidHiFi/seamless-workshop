# 2026-12-03 Moonlight dock in Seamless Taskbar (0.4.97)

Owner ask: a small dock after the media island with one button per Moonlight PC (Foxtrot, Warden).
Click to stream the Desktop app, click again to close the stream (the session keeps running on the
other PC). This PC's own button is hidden. Live stream: gradient edge stays lit plus a green dot.

## What changed
- New module 17 `moonlight` (namespace `mod_moonlight`), kModCount 17 -> 18. Needs the AI usage
  module on (it borrows its dock host). Source: `work/2026-12-03-moonlight-dock/moonlight_block.cpp`,
  spliced by `patch.py` onto live 0.4.96 (the stats thread's two-row build).
- The installer asked for the shared settings window code to be brought up to the template first
  (menu animation changes from another thread): `settings-engine.py sync --staged` then
  `work/2026-11-20-ai-usage-settings/apply.py`. No hand edits there.

## Quarantine override
- `quarantine.json`, `local@seamless-taskbar` testPcPassed: old version 0.4.96 path -> new
  `{version 0.4.97, ownerOverride true}`. Owner chose "skip the test PC" at 3:25 pm (virtual machines
  are banned since 1 pm). The 60 s live load watch stood in.
- Backup: `backups/quarantine.json.bak-20261203-1525`. Rollback: copy it back.

## Settings written (HKLM ...\Mods\local@seamless-taskbar\Settings)
- moonlight.moduleOn = 1 (new), moonlight.app = Desktop, moonlight.laptops = Foxtrot,
  moonlight.showNames = 1, moonlight.path = '' (all new values; updaters read 0 or blank otherwise).
- Backup: `backups/seamless-taskbar-settings.bak-20261203-moonlight.reg`. Rollback: delete the five
  `moonlight.*` values, or import the .reg after removing them.

## Rollback of the mod
- Install-StagedMod keeps the old build when a compile fails. To go back after a good install,
  install live 0.4.96 again (hash ac6fbb65...) or switch the module off in the Modules menu.

## Results
- 4:11 pm install: registry 0.4.97 (was 0.4.96), 60 s load watch "desktop fine", tray dock line-up
  ok, auto-published (mods 72406b1, feed 3d28f15).
- First install try failed to compile: `settings-engine.py sync` added the new kSetMenu* constants
  line and left the old one, in both the stset and aiset copies ("redefinition of
  kSetMenuSubDelayMs"). Deleted the two old lines by hand; posted as a coop finding.
- Sync also bumped the version to 0.4.98; set back to 0.4.97 (live was still 0.4.96).
- 4:20 pm: a "Foxtrot" text element sits at x 632 on the bar, right after the media island; no
  Warden button (this PC), as asked.
- 4:23 pm live click on Foxtrot: Moonlight started `stream "Foxtrot" "Desktop" --no-quit-after`
  and the "Foxtrot - Moonlight" stream window opened within about 8 s.
- The test's second click missed: it sent Ctrl+Alt+Shift+Z first to free the mouse, which most
  likely turned Moonlight's mouse capture on, so the cursor never reached the bar. Test fault,
  not a mod fault. Retried without the key combo (see below).
- Screen recorder (vcap, monitor 0, no audio) crashed (ffmpeg rc 3752568763); stills used instead.
- 4:30 pm retry: the owner was at the PC (T3 in front, input 0 s ago), so no more clicks. The
  real second click (disconnect by click) is unverified. The mod's own close step (WM_CLOSE to
  the stream window) was run by hand on the test stream: Moonlight closed in 1 s.
- Captures by PrintWindow, no input: `work/2026-12-03-moonlight-dock/live/` 4-bar-live (laptop
  icon, green dot, gradient edge) and 6-bar-idle (grey edge, no dot) after the stream closed.
- Published copy in davids-windhawk-mods is 0.4.97 with the module.

## 0.4.98: one Moonlight button, one dock look (owner, 2026-12-03 evening)
Asked: the white Moonlight glyph becomes Moonlight's own ring in the blue-to-mauve gradient, on the
bar and on Moonlight's app icon everywhere; one button, click opens a menu of Moonlight's PCs, pick
one to stream, green dot plus PC name while live, click again to close; every dock on the bar gets
the same fill inside (the media island and the audio bars looked different).

Changes (built by `work/2026-12-03-moonlight-dock/patch2.py` from live 0.4.97, hash 5c30dc3e...):
- New `namespace house` after the first Mocha palette: one solid dock fill FA1E1E2E, rest edge
  E645475A, hover fill BF181825, the blue-to-mauve gradient, height 34, radius 10, edge 2. The
  acrylic fills sampled what sits behind the bar, so the same brush showed a different shade at
  every spot; that was the colour mismatch.
- Every bar dock uses it: System Info island, media island, tray docks, clock, AI group dock,
  focus and notes docks; the three IslandEdgeBrush copies and the four hover fills too. Menus and
  flyouts keep their own glass on purpose.
- Moonlight block replaced (`moonlight_block_v2.cpp`): one button, the ring drawn as an ellipse
  plus four lines sharing one gradient brush; 7 px dot (green live, yellow connecting); the PC name
  shows while not idle; a click while live closes the stream, otherwise a native menu lists the
  PCs. Moonlight's own windows get the gradient ring icon (restored on unload). The laptops
  setting is gone.
- Readme, settings text and the style guide (`docs/mod-style-guide.md`, "Taskbar docks share one
  look") updated. New docks take their look from `house::` only.

Other changes:
- quarantine.json: taskbar testPcPassed set to 0.4.98 with ownerOverride (owner said skip the
  test PC). Backup `backups/quarantine.json.bak-20261203-1656`. Rollback: copy it back.
- Moonlight shortcuts (Start menu and public desktop) now point at
  `C:\ProgramData\SeamlessIcons\moonlight.ico` (was the exe's own icon, ',0'). Backups in
  `backups/moonlight-shortcuts-20261203-1702`. Rollback: copy the two .lnk files back.

### Results
- Install: 0.4.98 went live at 5:48 to 5:49 pm (registry 0.4.97 -> 0.4.98, CLI exit 0, tool
  process restarted, 60 s watch clean, dock line-up ok). Auto-published: mods repo e65b066, feed
  1deaa9d.
- Template hand merge on the way: `settings-engine.py sync --staged`, then
  `merge/aiset_merge.py` for the AI usage settings copy (Set_DrawLinkRow merged by hand: the
  template's measured label height, the copy's icon-less row). `docs/settings-engine.json` backed
  up and the copy's Set_DrawLinkRow rebaselined.
- First compile failed: `house` sat inside `namespace stset`. Moved to top level, just before it.
- 5:34:43 pm Explorer crash was not this mod: another thread's Seamless Explorer 1.1.12 load,
  inside the Windhawk engine's reload thread (dump explorer.exe.30008.dmp). The gate held this
  install until 5:45.
- Real capture (gfxcapture, main screen index 3) showed the stats dock and the audio-bars dock
  still see-through: their inside matched the bar between docks pixel for pixel. Cause: Taskbar
  Styler rule 23 set `Background` to #00000000 on TaskbarIsland_SystemInfo, _Apps and _Media,
  which overrides the mod's own fill. The tray (rules 12 to 16), AI usage (41), clock (44) and
  Logitech battery (56) docks used a see-through blur, so they shifted with the wallpaper too.
- Fix 5:56 pm: one batched styler write set all nine to `<SolidColorBrush Color="#FA1E1E2E"/>`,
  the house fill. Backup `backups/taskbar-styler-settings.bak-20261203-1756.reg`. Rollback:
  `reg import` that file (elevated), then bump SettingsChangeTime.
- After, 5:57 pm real capture (`work/2026-12-03-moonlight-dock/v98/gfx-bar-after.png`): inside
  every dock now reads 1E1E2E (stats, audio bars, Moonlight, Focus, AI group, tray, clock; app
  button 1F1F2F). Before: stats 181A2D to 1C1D32, audio 1E1F33, tray 1E1E32. Explorer held
  (shell pid 13960 at 5:58 pm, no crash events). Stats numbers still move between captures.
- Not checked live: the Moonlight menu, connect, live dot and second-click disconnect. The owner
  was at the PC (last input 0 s), and a stream would take over the screen.

## Status dot back on (2026-12-04 2:08 am)

- Owner: "it doesn't show the little dot indicating that I'm connected. Fix that."
- Cause: 0.4.99 made the dot optional, off by default, so `moonlight.statusDot` was 0.
- Change: `HKLM\SOFTWARE\Windhawk\Engine\Mods\local@seamless-taskbar\Settings`
  `moonlight.statusDot` 0 -> 1, then `SettingsChangeTime` bumped so the mod reloads it.
  No reinstall. Explorer untouched (still the 1:42 am process).
- Proof: registry reads 0x1. Not seen live: no Moonlight stream was running.
- Rollback: import `backups\seamless-taskbar-settings.bak-20261204-0215.reg`, then bump
  `SettingsChangeTime`.

## 2026-12-04 installs
- Taskbar 0.4.113 installed (clock pills, smooth module switching, Layout page) on the owner's skip-the-queue order; desktop fine after 60 s, no Explorer crashes, auto-published. Dock Chrome flick fix already live via another thread (0.3.43).
- Proof: D:\Agent Work‚6-12-04-taskbar-proof\clock4x.png
