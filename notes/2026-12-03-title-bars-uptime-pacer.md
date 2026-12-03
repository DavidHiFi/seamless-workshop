# Seamless Title Bars: uptime clock pacer (1.3.31, shipped inside 1.3.32)

Problem: the uptime seconds froze for up to 3.5 s now and then.
Cause: the clock was driven by a 1 s WM_TIMER on DWM's event thread. WM_TIMER is the lowest
priority message and Windows coalesces it, so ticks bunched up and some were skipped.

Fix:
- A small pacer thread waits on a high-resolution waitable timer and posts one
  WM_APP+0x34 to the mod's message window. The work itself still runs on the event
  thread under the DWM lock, as before (the cross-thread safety rule is unchanged).
- Each tick arms the next wake for when the soonest window's next second turns over
  (plus 5 ms), using the precise system clock. The old 1 s WM_TIMER stays as a backstop.
- Six counters in the shared block "Local\SeamlessTitleBarsHotDock" at offset 216:
  ticks, late ticks (>250 ms), worst lateness, worst queue wait, worst lock wait, worst work time.
  Read them with work\2026-12-03-uptime-tick\counters.py.

Shipped as part of 1.3.32 together with the centred title fix from thread f3f7a3e4,
so dwm reloaded once. The admin Terminal change from thread 814446d0 was taken back out at
its request.

Test PC: not run (VMs off). Owner said "get it done" after being asked; quarantine.json
testPcPassed records that for 1.3.32. The 60 s load watch still ran.

Measure: work\2026-12-03-uptime-tick\tickprobe.py films a title strip every 20 ms.
Before (1.3.30, 90 s): longest freeze 3.5 s, 2 freezes over 1.3 s.

Rollback: reinstall 1.3.30 (sha256 061e0816...) through scripts\Install-StagedMod.ps1;
a copy is in the Windhawk backups taken by the installer.

## Result (4:50 pm install, 1.3.32 live)
- Settings window synced to the template first (installer refused with exit 4 otherwise); version kept at 1.3.32.
- After (90 s, same NanaZip window): 90 changes, longest gap 1.08 s, none over 1.3 s, none under 0.7 s.
- Counters after ~24 min: 1437 ticks, 0 late, worst lateness 56 ms, worst lock wait 50 ms.
