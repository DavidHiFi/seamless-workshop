# Title dock flicker (Seamless Title Bars 1.3.34)

Owner, 2026-12-04: the middle dock showing the focused app's title keeps flickering.

## What it was

- The dock itself never missed a frame: render counters showed 0 misses, and filming the
  title strip showed no blips in active or inactive windows.
- The flicker was focus changes. Each time focus left the window and came back, DWM dimmed
  the title text and then brightened it again.
- The uptime part (" • 5m 40s") used one fixed colour (#A6ADC8) whatever the focus. On a
  focused window it sat a step quieter than the title. On an unfocused one it stayed bright
  while the title went grey, so every focus flip swapped which half of the dock was bright.
  That inversion is what read as a flash.
- Focus flips came from short-lived windows taking the foreground: Tk windows from python
  scripts (some from this thread's own test window, testwin2.pyw) and Moonlight ghost
  windows. A 170 s watch afterwards (tkwho.py) caught no Tk grabs.

## Fix

- New SuffixColour() beside DrawTextLayout_Hook: reads the title brush DWM draws with and
  scales the uptime colour to 0.8 of the title's brightness (capped at the set colour),
  copying its alpha and opacity. The uptime now dims and brightens with the title.
- Shipped as 1.3.34 on top of the centring thread's 1.3.33 (thread f3f7a3e4), one dwm load,
  installed by that thread.

## The real flicker: Seamless Dock title pill (0.3.41)

Owner found it: qBittorrent rewrites its title with speeds every second, and the taskbar's
middle title pill (Seamless Dock, BeginTitleChange) cross-faded on each rewrite. The old
guard only skipped a change within 400 ms of the last, so a 1 s ticker animated every time.

- Fix: same window + new title = swap the text, no animation. The pill animates only when
  the focused window changes. Patch script: C:\Users\Public\dock-title-still-patch.py.
- 0.3.41 also folds in the "Chrome Legacy Window" filter from the staged
  seamless-dock-mine.wh.cpp (another thread's 0.3.40 that never shipped).
- Built on top of thread 8ea73e72's 0.3.40 and installed after it.
- Rule added to AGENTS.md: animate a title pill only when the focused window changes.

## Proof and tools

work\2026-12-03-uptime-tick\: statefilm.py (film the title strip), fgwatch.py (log foreground
changes), tkwho.py (name the script behind a Tk focus grab), flickprobe.py.

Lesson: never open Tk test windows for focus tests; one took the foreground.
