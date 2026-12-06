# Mocha App Icons (2026-11-22)

Owner asked for a quick audit of the app-icon mod (Mocha Steam Icons) and for Ableton
Live and Yap Fast to get the same blue-to-mauve tile as T3 and Steam, on the window,
the taskbar button and the shortcuts. These two are third-party apps, so this is an
owner-asked exception to the "Catppuccin icons: Windows apps only" rule.

## Audit of Mocha Steam Icons

- Sound: keeps Steam's own icons and hands them back when off, restores shortcuts from
  saved copies, keeps icons alive at unload if a window did not answer.
- Small bug: the icon file is only rewritten when its size changes, so a redrawn icon
  of the same size would never land. Fixed in the new mod (compares the bytes).
  Steam's copy still has it; fold the same fix into its next version.
- Timing bug (found while proving this job): the dock redraw goes out in the same
  instant as the shortcut change, and the taskbar then keeps the old picture. Fixed in
  Mocha App Icons 1.0.2 (waits 2 s first). Steam's 1.0.1 (installed by another thread,
  davids-windhawk-mods 286f93a) has the same order; fold the wait into its next version.
- Limit: Steam is hard-coded (exe names, fixed shortcut list), so a sister mod was made
  instead of bending it.
- Its readme linked a preview image that did not exist; added
  `media/previews/mocha-steam-icons.png` (davids-windhawk-mods 42ef0cf).

## What was made

- Icons: each app's own mark lifted from its exe and painted crust #11111B on the
  #89B4FA to #CBA6F7 tile (corner 0.26). `work\2026-11-22-app-icons\make_icons.py`
  -> `Ableton-Mocha.ico`, `Yapfast-Mocha.ico` (16 to 256 px).
- Mod `mocha-app-icons`, built from the Steam engine by `patch_mod.py`.
  Loads into `Ableton Live*.exe` and `yapfast.exe`. Switches: ableton, yapfast,
  windowIcons, shortcutIcons, trayIcon (all on).
  - Icon files: `%LOCALAPPDATA%\Mocha App Icons\<Ableton|Yapfast>\*.ico`.
  - Shortcuts: any .lnk in Start (user and shared), Desktop (user and shared) and the
    taskbar pins that points at the app's exe, or borrows its icon (like
    "Audio - Use Ableton"). Original copied to
    `%LOCALAPPDATA%\Mocha App Icons\<app>\<hash>.lnk` first.
- `scripts\mod-consistency.py`: mod added to the state-icon exemptions like the Steam
  one (it swaps the app's own tray icon and draws none of its own).
- Preview `media/previews/mocha-app-icons.png` and category "Windows and menus" in
  davids-windhawk-mods (42ef0cf).

## Old -> new

- Ableton Live 12 Suite.lnk (taskbar pin, shared Start) and "Audio - Use Ableton.lnk":
  icon `...\Ableton Live 12 Suite.exe,0` -> `%LOCALAPPDATA%\Mocha App Icons\Ableton\Ableton-Mocha.ico,0`
- Yapfast.lnk (Start, Desktop): icon `yapfast.exe,0` ->
  `%LOCALAPPDATA%\Mocha App Icons\Yapfast\Yapfast-Mocha.ico,0`

## Rollback

- One app: turn its switch off in the mod settings. All: disable the mod. Window and
  tray icons go back at once, shortcuts are copied back from the saved originals.

## Test log

- ~11:11 am: 1.0.0 installed and published. No icon showed: `CreateDirectoryW` cannot
  make the two-deep `Mocha App Icons\<app>` folder, so the icon write failed and nothing
  else ran. A disable/enable toggle did not help.
- ~12:00 pm: 1.0.1 installed (`SHCreateDirectoryExW`, byte compare) and published
  (8d1a046). Proved at 12:05 pm, no input (`verify.ps1`):
  - Mod dll loaded in Ableton and both yapfast processes; both .ico files written.
  - All five shortcuts read back the Mocha icon (Ableton pin, shared Start, Audio - Use
    Ableton; Yapfast Start and Desktop). Originals saved beside the icons.
  - Ableton and Yap Fast windows return the Mocha icon (`proof\win-*-big.png`).
  - Taskbar still showed the old pictures (`proof\taskbar-1206.png`).
- 12:08-12:12 pm, out of process, no input: the right fix is order. SHUpdateImage and
  the dwItem2 form did nothing; SHCNE_ASSOCCHANGED did nothing (Explorer not restarted).
  SHCNE_UPDATEIMAGE (index in dwItem1) for the old exe picture flipped Yap Fast;
  SHCNE_UPDATEITEM on the Ableton shortcuts, 2 s wait, then the same redraw flipped
  Ableton (`proof\taskbar-1212-zoom.png`). Both now show the Mocha tile.
- 1.0.2 staged (`C:\Users\Public\mocha-app-icons.wh.cpp`): waits 2 s (or until the mod
  stops) before the redraw, so a fresh setup or a switch change lands on the taskbar.
- ~12:21 pm: 1.0.2 installed and published (davids-windhawk-mods a81140d, feed 83240a5).
- 12:19 pm: another thread restarted Explorer (shortcut arrows 2.0.1 proof). At 12:23:15
  Windows saved the Ableton taskbar pin again with a blank icon (`,0`), so Ableton's
  button went back to the old dark "Live" picture. Yap Fast is not pinned and kept its
  tile. Redraw nudges could not help while the pin itself pointed at the exe.
- 1.0.3: the mod watches the taskbar pin folder and, 3 s after any change there,
  re-themes the pins and asks the taskbar to redraw. Base for the install was the live
  1.0.2 source (CRLF, hash A245A6B4...).
- 12:35 pm: 1.0.3 installed and published (mods d4404c0, feed 630778f). Its first pass
  put the Mocha icon back on the pin at 12:35:29 (dll loaded in Ableton and both
  yapfast). The button only redrew after an out-of-process nudge (UPDATEITEM, 2 s,
  UPDATEIMAGE 495): `proof\taskbar-v103b-zoom.png`, all tiles Mocha.
- 12:40 pm replay (`replay-pin-reset.ps1`): copied the saved original over the pin, as
  Windows did. The watch put the Mocha icon back within 12 s, no input. The taskbar
  kept the tile throughout.
- Not proven: that the mod's own redraw repaints the button after a real Explorer
  restart (no restart done for it). If Ableton shows the old picture after the next
  one, the redraw index read inside Ableton is the suspect; the fix to try is the
  `-1` (all images) form. Steam's mod: fold in the 2 s wait and the pin watch.
- No error boxes, Ableton responding with its unsaved set untouched.

## Mocha Steam Icons 1.0.2 (fold-in)

- `work\2026-11-22-app-icons\patch_steam.py` on the live 1.0.1 (hash DC764CFF...):
  byte compare in WriteIcon, 2 s wait (or stop) before the taskbar redraw, and a
  taskbar-pin folder watch in steam.exe only (re-themes 3 s after a change).
  Steam's icon folder is one deep, so CreateDirectoryW stays.
- 1:55 pm: installed (desktop fine after 60 s) and published (mods a980501, feed 5b38547).
- `verify-steam.ps1`, no input: 1.0.2 loaded in steam.exe; pin, both Start entries and
  the desktop shortcut read `Steam-Mocha.ico,0`. Replay: saved original copied over the
  pin (`,0`); the watch put the Mocha icon back within 12 s. Taskbar kept every tile
  Mocha (`proof\taskbar-steam-after-zoom.png`).
- Rollback: the installer's backup `local@mocha-steam-icons-20261122-1355.wh.cpp`.

## qBittorrent (2026-12-04)
- Route: qBittorrent's own theme, not Seamless Icons (1.0.5 is still quarantined). build.py in `D:\Agent Work\2026-12-03-qbit-rice` copies the riced icon over `icons/qbittorrent.png`, `.ico` and the four `qbittorrent-tray*.png` files. qBittorrent reads the .png, not the .ico.
- Proof: WM_GETICON on the live window shows the blue to mauve tile (`work\2026-12-04-qbittorrent-icon\before-after-4x.png`).
- Start shortcut `ProgramData\...\qBittorrent\qBittorrent.lnk`: old `,0`, new `%LOCALAPPDATA%\Mocha App Icons\qBittorrent\qBittorrent-Mocha.ico,0`. Backup `C:\Users\Public\qBittorrent.lnk.bak-20261204-icon`.
- Rollback: restore `build.py.bak-20261204-icon`, run rebuild-and-apply.ps1; copy the shortcut backup back (admin).

## qBittorrent on the dock (2026-12-06, Seamless Taskbar 0.5.26)
- Why it stayed stale: the dock reads a program's own file icon before the window icon, and only mapped Settings and NVCleanstall to their Mocha icons (`ThemedIconFile`). The 12-04 work changed qBittorrent's window, tray and Start shortcut, never the program file, so the dock kept the stock "qb".
- Fix: `ThemedIconFile` maps `qbittorrent.exe` to `%LOCALAPPDATA%\Mocha App Icons\qBittorrent\qBittorrent-Mocha.ico`. Staged by `work\2026-12-06-qbit-dock-icon\stage.py` on the live 0.5.25.
- Rollback: the installer's 0.5.25 backup in ModsSource, through `Install-StagedMod.ps1`.
