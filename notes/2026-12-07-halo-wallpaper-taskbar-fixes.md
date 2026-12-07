# 2026-12-07 Halo, wallpaper and taskbar fixes

- Halo Launcher 0.6.35: search text and caret moved right (QueryLeft 22); glass reset (accent off, then acrylic) on every show so the panel is frosted again. Installed 11:50 am, 60 s watch fine.
- Seamless Wallpaper 1.2.4: the fallback painter draws the picture once per screen, so an Explorer restart no longer zooms it across all screens. The first build failed on x86 (a lambda passed to EnumDisplayMonitors has no CALLBACK); a named CollectPaintArea fixed it. Installed 12:32 pm, watch fine.
- Seamless Taskbar 0.5.32: live 0.5.30 (meters, another thread) plus the Win-reveal worker as `[[clang::no_destroy]] std::optional<std::thread>`. A plain global thread aborted Explorer at exit (dump explorer.exe.20560), leaving a black dead taskbar. Installed 12:46 pm, watch fine. Dock line-up check skipped: a fullscreen game hid the bar.
- Notes icon bobbing: no dock moves in a 10-minute log watch. Not reproduced.
- The notes-icon thread's 0.5.31 was built on 0.5.29 and must be rebased on 0.5.32.
- Rollback: backups beside each mod source (`.bak-20261207-*`) and the job folder `work\2026-12-07-halo-fixes\`.
