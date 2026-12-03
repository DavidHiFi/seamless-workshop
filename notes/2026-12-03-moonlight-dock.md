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
