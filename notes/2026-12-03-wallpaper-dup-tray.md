# Seamless Wallpaper 1.2.3: one wallpaper button, for good

Owner (2026-12-03): the wallpaper switcher button showed four times in the tray. Third time back.

## Cause
The switcher runs in "the shell" process, picked by exe name. 1.2.2 shut out other mods'
`-tool-mod` helpers, but folder windows also run as `explorer.exe /factory,{75dff2b7...} -Embedding`
COM hosts. Each one loaded the mod, saw "explorer.exe" and added its own tray button (same uID,
different window, so Windows shows each). Proof before the fix: 4 `SeamlessWallpaperSwitcherHost`
windows, in pids 13960 (shell) + 3 factory hosts. The generator `dispatch.cpp` never got the 1.2.2
fix, so a rebuild would also have brought the bug back.

## Fix (two locks)
1. `WhichProc`: explorer.exe with `-tool-mod`, `/factory`, `-Embedding` or `/separate` counts as Other.
2. Named mutex `Local\SeamlessWallpaperSwitcherTray`: only the process that creates it runs the
   switcher; any other skips it. Freed on Stop or when that process dies, so a restarted shell
   takes over. Settings reload does not loop when another process owns the button.

Applied to the live source (`work\2026-12-03-wallpaper-dup-tray\patch.py`) and to the generator
(`work\2026-11-24-mod-suites\wallpaper\dispatch.cpp`, `gen.py` version, `suite.json` 1.2.3).

## Check
`work\2026-12-03-wallpaper-dup-tray\count.ps1` counts host windows per process: must be 1, the shell.

## Rollback
Install-StagedMod backup of 1.2.2 (`backups\settings-material\local@seamless-wallpaper-<stamp>.wh.cpp`);
generator files have `.bak-20261203-*` copies beside them.
