# Seamless Overclocker 0.1.0 (2026-11-28)

Tool mod that sets GPU power limit, core and memory offsets, temperature limit and fan mode through
MSI Afterburner's control memory (MACM), with a read-back check after every write. CPU is read-only.
It never touches Afterburner profile files.

Job folder: `work\2026-11-28-seamless-overclocker\`.

## Audit fixes before the first load

- `__ImageBase` was used but never declared. The offline check missed it because `compile-defs.h`
  declared it; that declaration is gone so the check matches the real build.
- Uninit stops the tray thread first, then closes the settings window, so no window can open after.
- Status readings skip Afterburner's "no data" values (FLT_MAX) and take the first GPU 0 entry only.

## Test PC

- Run 1: compile error above. Run 2: tool process gone before the first check, no crash event.
- Run 3: killed by a T3 restart mid-run. Run 4 starts from a one-shot scheduled task (`launch.ps1`).
- Run 4 found the cause (debug output): Windhawk starts the tool without admin, the silent admin
  relaunch failed where Windows wants a prompt, and init returned FALSE, so the tool closed.
  Fix: keep running without admin; Apply and Stock refuse with a tray notice when not admin
  (Afterburner runs as admin and ignores posts from below). Apply now always shows a tray notice
  with the result, which it never did before.

## Live values to restore after any apply test

Power 108%, core +150 MHz, memory +1000 MHz, temperature 88 C, fan auto.

## Tower install and publish (8:00 am)

- Test PC runs 5 and 6 passed all 8 steps, no app errors, no crash dumps.
- 0.1.0 installed 7:59 am, desktop fine after 60 s. 0.1.1 at 8:04 am fixes the repo links (homepage,
  preview, About page) that still named the old repo. Runs as `windhawk-mod-elevated.exe`, about 15 MB.
- The main clone sits on another thread's branch, so publish ran from a separate clone
  (`D:\Agent Work\overclocker-publish`, deleted after). Source, readme, preview, presets and feed are live;
  filed under Gaming in `mods/categories.json`.
- Portfolio mods card mentions it (commit 9aa30d4).
- No GPU values were applied on the tower. Afterburner profiles untouched.
