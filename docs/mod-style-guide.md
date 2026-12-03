# Mod style guide

How every Windhawk mod in this workspace is named and described, so it reads
like a mod from the Explore catalog. Adopted 2026-10-04 at the user's request;
apply it to every new or updated mod.

## Names and ids

- No personal names in `@id`, `@name`, file names or folder names.
- `@author` lists `DavidHiFi` first, then the original creator and developers of
  every mod, fork, port or code source the mod is based on, the same names its
  Credits section gives (user, 2026-10-13). A mod with no upstream lists only
  `DavidHiFi`. The GitHub links are the other place the author appears.
- Every mod carries `// @donateUrl       https://ko-fi.com/DavidHiFi` right
  after `@homepage`, so Windhawk shows the Donate button (user, 2026-10-24).
  Forks replace the upstream donate link; the original authors keep their
  credit in `@author` and Credits.
- Write the name, description, settings text and readme with the `humanizer`
  skill: short plain sentences a non-technical person understands, no jargon.
- Name the mod after what it does, in plain words a non-programmer would use:
  "Window Manager", "Taskbar Weather", "Shell Font Changer".
- A fork that extends a catalog mod keeps the original name plus **Plus**
  ("Better Volume Mixer Plus", "Taskbar System Info Plus"). A port of a known
  app may use that app's name ("AltSnap", "Translucent Flyouts").
- No "fork", "by X", version numbers, "with Y" or dashes in the name.
- `@id` is lowercase-kebab and matches the name. Check that the id is free in
  `ramensoftware/windhawk-mods/mods/` before using it. Changing an installed
  mod's id means migrating its registry key, settings, LocalStorage and
  mod-storage folder (see `scripts\2026-10-04-mod-id-migration.ps1`).

## `@description`

One line, under about 100 characters, no trailing period. Say what the user
gets, not how it works: "Current weather on the taskbar with a details card on
hover. No Widgets, browser or API key needed".

## Settings block (owner rule, 2026-11-04)

Every mod with settings writes its `==WindhawkModSettings==` block the way the
StartPad mod (Frankh93) does. Reference copy:
`docs\reference\startpad-settings-block.yaml`.

- Each setting has a short plain `$name` and a `$description` that says the
  range and the suggested value ("4 to 12 (Suggested: 8).") or what on and off
  do ("When off, the Windows key opens the original Start menu.").
- Choices use `$options` with readable labels (`light: Light`), never raw ids.
- Order settings the way a person thinks: opening and keys, layout, icons,
  background, look (colors, glow, opacity), extra bars, behavior.
- Give the user many knobs for the look: accent color (Catppuccin Mocha blue
  `#89B4FA` default), glow strength and size, surface opacity, alignment.
- Never rename an existing key when rewording; saved values live under it.
- Defaults live in the schema; clamp every value in code.
- Every mod that draws a window, flyout, panel or menu animates it open and closed
  (owner rule, 2026-11-24) and carries two settings for it, grouped under Motion on
  its Appearance page:
  - `flyoutAnimation` (or `<surface>Animation`): "Open and close animation", on.
  - `animationSpeed`: "Animation speed", `global` (Follow the global speed),
    `veryQuick`, `quick`, `normal`, `relaxed`, `slow`; default `global`.
  The global base lives in `HKCU\Software\DavidHiFi\Motion` (`Enabled`, `Speed`), and
  Windows "Animation effects" off makes it still. Look and timing: the rice recipe,
  `references\style.md`, Motion. Worked example: Network Speed Test Plus 2.4.0.
  A mod carries only its own toggle and speed. The all-mods animation switch lives only in
  Seamless Workshop's All mods settings; never copy it into another mod (owner, 2026-12-03).
- Settings window (engine mods, template 2.7.8 on, 2026-12-03): the Look tab's Settings
  window group gets `settingsAutoApply` ("Apply changes straight away", off). The engine adds
  the row by itself; the YAML block still lists it after the other settings-window entries.
  Off or missing keeps Save. Keys that delete, reset, wipe or turn off protection are marked
  with `Set_NeedsConfirm` so they still wait for a press. Pages are full width with fluid
  columns, list pages get the engine's Grid / List switch, and About links show each site's
  picture. Details: `docs\settings-gui-standard.md`.
- Tray menus: the Seamless Workshop menu motion is the standard for every tray menu
  (owner rule, 2026-12-03). Open 160 ms ease-out, close 120 ms ease-in, both times the
  speed scale; an 8 px rise (10 px for Slide only, no fade); style and speed come from
  `HKCU\Software\DavidHiFi\Motion` (`Style`, `Speed`, `Enabled`), set in the Workshop's
  All mods settings. Submenus appear at once. Engine mods get it from the shared
  `Set_TrayMenu` (`settings-engine.py sync`); mods with Windows-drawn tray menus get it
  from `work\2026-12-03-tray-motion\native-motion.py`. A tray menu that opens or closes
  instantly is a defect.

## Readme layout

```
# <Name>

One or two sentences: what it does and why you would want it.

![<Name> preview](https://raw.githubusercontent.com/DavidHiFi/davids-windhawk-mods/main/media/previews/<id>.<png|gif>)

## Features
- **Bold lead-in.** Short plain sentence.   (4-8 bullets, the things people care about)

## Default shortcuts / How to use / Setup   (only what is needed; a table for shortcuts)

## Notes or Tips   (conflicts to disable, limits; short)

## Credits
Based on [Original](https://windhawk.net/mods/<id>) by <author>. <License>.
```

- Every mod has a preview: a PNG screenshot, or a GIF (8-15 fps, under 3 MB)
  when the feature is motion. Crop tight; no personal titles, accounts,
  locations or notifications. Files live in `davids-windhawk-mods\media\previews\`.
- Plain, friendly English. No internal history ("this fork adds", "on this
  machine"), no implementation detail unless the user needs it to set
  something up, no walls of text. Troubleshooting stays short.
- Credits go last, one short paragraph, with links to the originals.

## Sleep when idle

Every mod that owns a timer, a hook or a background thread follows the sleep-gate
standard (decided 2026-11-29, plan in `reports\2026-11-29-windhawk-idle-plan.md`):

1. Off means off. A feature switch unhooks hooks and kills timers the moment it
   turns off. A low-level keyboard or mouse hook may not stay installed while the
   feature that uses it is disabled.
2. Hidden means asleep. A GUI or tray tool starts its fast timers when its window
   shows and kills them when it hides, then empties its own working set
   (`K32EmptyWorkingSet`) so an idle host sits near 10-20 MB.
3. Events over polls. Fullscreen, foreground, z-order and file-change states come
   from `SetWinEventHook`, `ReadDirectoryChangesW` or `SHChangeNotify`. A poll is
   allowed only when no event exists, and then it backs off: 1 s while active,
   10 s when the desktop is idle, paused during fullscreen games or video.
4. One shared game check. Mods that need a fullscreen/foreground-game probe reuse
   the same quiet-fullscreen logic as seamless-crash-watch; do not write a second one.
5. Idle RAM. Any host that holds more than 50 MB joins crash-watch's quiet system
   (5-minute idle trim + power eco) or trims itself. No host keeps an image cache
   while hidden.

Reviewer checklist for a new or edited mod: find every `SetTimer` and say what
kills it; find every hook and say what unhooks it; if a timer can run while the
feature is off or the window is hidden, it is not done.

## Taskbar docks share one look (owner, 2026-12-03)

Every dock and widget on the Seamless Taskbar bar takes its look from the `house`
namespace near the top of the mod, and nowhere else:

- Fill: `house::DockFill()`, solid Mocha base at 0xFA. Never an acrylic brush on a
  bar dock: acrylic samples what sits behind the bar, so the same brush showed a
  different shade in every spot (the media island and the audio bars did not match).
- Edge: `house::RestEdge()` (2 px #45475A) at rest, `house::EdgeBrush(true)` (the
  blue-to-mauve gradient) on hover or while the dock is live.
- Hover fill inside a dock: `house::HoverFill()`.
- Size: `house::kHeight` 34, `house::kRadius` 10, `house::kEdgeWidth` 2.

A new dock that sets its own colour, or a second copy of these values, is not done.
Menus, flyouts and settings windows keep their own glass; this rule is for the bar.
