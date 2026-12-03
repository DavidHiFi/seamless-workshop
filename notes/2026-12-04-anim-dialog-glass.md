# 2026-12-04: every window animates, dialog glass dark again

Owner: classic dialogs (Sound) did not wobble when dragged, the genie minimise and the
restore/close effects were gone, and the dialog fill was light lavender again.

## Animations (Seamless Window Manager setting)

- Cause: `animations.enabled` was 0 under the window manager's settings, so genie
  minimise/restore, launch, close and window switch were all off.
- Change: `animations.enabled` 0 -> 1, SettingsChangeTime bumped (elevated script
  `work\2026-12-04-anim-dialog\enable-anim.ps1`).
- Backup: `work\2026-12-04-anim-dialog\swm-key.bak-20261204.reg` (whole mod key before).
- Rollback: import that .reg file elevated (or set `animations.enabled` back to 0 and bump
  SettingsChangeTime).
- Proof: `work\2026-12-04-anim-dialog\window-animations.mp4` / `.gif`: a fresh window
  minimised and restored by the real minimise/restore messages (genie both ways), maximised,
  restored and closed (particle close). A quiet cross-process ShowWindow skips the genie
  because the hook lives in the window's own process; test with WM_SYSCOMMAND.

## Dialog drag wobble (Seamless Wobbly Windows 1.2.24)

- Cause: classic dialogs run their own dialog message path (DefDlgProc / IsDialogMessage),
  which skipped the drag arm hooks.
- Fix: 1.2.24 hooks DefDlgProcW/A and IsDialogMessageW/A too. Old source backed up as
  `work\2026-12-04-anim-dialog\wobbly-1.2.23.wh.cpp`. Rollback: reinstall that file.
- Live 1:01 am 2026-12-04 (load gate watch: desktop fine), published (mods 927be7e, feed 4ddb111).
- Live drag proof: done about 1:50 am under the desktop lock. The Sound dialog was dragged by
  its title bar with real input and it bends and skews while it moves:
  `work\2026-12-04-anim-dialog\dialog-drag-wobble.mp4` / `.gif`, script `drag-proof.py`.

## Quarantine override for Seamless Controls 1.0.22

- The load gate refused 1.0.22: Controls is quarantined since 2026-12-03 (gh.exe copy on 1.0.18).
- The owner's "Skip the test PC" order (repeated 2026-12-04) is recorded the same way as 1.0.20
  and 2.0.3: `1.0.22` added to `testPcPassed.version` with a proof line. Entry not removed.
- Backup: `backups\quarantine.json.bak-20261204-0110`. Rollback: copy it back over quarantine.json.

## Lavender dialog fill (Seamless Controls 1.0.22)

- Cause: Seamless Controls asks GetWindowCompositionAttribute whether a window has glass.
  On this Windows build that call always fails, even inside the window's own process, so it
  thought Flyouts' glass windows had none and painted the dark plates (#1E1E2E) over the
  blur. On glass that stacks and reads lavender (body about #4A496A).
- Fix: 1.0.22 hooks SetWindowCompositionAttribute and remembers the accent each window is
  given; glass that lands after the first paint triggers one repaint. Windows that got glass
  before the mod loaded are caught by Flyouts' caption props (SFCapArm / SFCapNotice).
- 1.0.22 is built on the staged 1.0.21 (another thread's unload fix and side-pane lines
  switch), synced to the settings template. Base: `work\2026-12-04-anim-dialog\controls-1.0.21.wh.cpp`.
- Rollback: reinstall live 1.0.19 (base hash 68cec6c8...) from the repo copy.
- Rule added to AGENTS.md (glass detection from the accent you saw set).
- Not installed on its own: the suites thread asked for it to ship inside Seamless Look
  (2.0.4 now, which replaces Seamless Controls). Its source carries the accent hook and the
  Flyouts caption-prop checks. My install runner was stopped and its task deleted.
- Live: Seamless Look 2.0.6 went in at 4:16 am under the old `local@seamless-controls` id
  (not a new `local@seamless-look` key), carrying the accent hook and caption-prop checks.
- Fill proof 5:33 am: Sound body #222234 / #1F1F2E (was lavender about #4A496A at 1:50 am).
  `work\2026-12-04-anim-dialog\sound-after.png`, side by side in `sound-before-after.png`.
  The capture's last-frame grab failed once on a short clip; a frame by number works.
