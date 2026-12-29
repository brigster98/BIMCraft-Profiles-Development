<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Nobody has tried it by hand on a real trackpad yet; a try is welcome. The full CI passed on every Linux and Windows job on the new main (#1279), run in our fork with #1258, #1265, #1268, #1269 and #1271 together (874f8114 here), the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52484215825). It shows red only for its macOS jobs: one never got a machine, and the other failed one shortcut test of #1272, since corrected; its other 4,215 desktop tests passed._

## In short

Today two fingers on a trackpad zoom, the same as a mouse wheel does. On a laptop with no mouse there is no easy way to pan a plan, because panning asks for a middle button.

Now, on a Mac and on Linux with Wayland, two fingers slide the view and a pinch zooms it, in every view: plans, sections, elevations, sheets, the Family Editor and 3D. In 3D, holding Shift orbits. On every system, Windows too, Alt (Option on a Mac) and a drag now pan every flat view.

A mouse works exactly as before: its wheel always zooms. Anyone who liked two fingers zooming can have it back in Settings > Mouse and Trackpad.

![The new Mouse and Trackpad page in Settings](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/trackpad/settings.png)

## What changes

- **Two fingers** pan a flat view and a 3D one. With Shift they orbit a 3D view round the selection, or round the point under the pointer.
- **A pinch** zooms, now in the Family Editor's flat views too.
- **Alt and a drag** pan a flat view, for a trackpad that can't be told from a wheel.
- **Settings > Mouse and Trackpad** is a new page with one choice, Pan (the default) or Zoom, for two fingers only.

## Which systems can tell a trackpad from a wheel

A scroll counts as fingers only where the system says so. When in doubt it is a wheel, and it zooms.

| System | How it is told | Two fingers |
|---|---|---|
| macOS | the system names what scrolled, and a trackpad's scroll belongs to a gesture (a Magic Mouse counts as fingers) | pan |
| Linux, Wayland | fingers come in points, a wheel in notches | pan |
| Linux, X11 | can't be told | zoom, as before |
| Windows | can't be told from what the window library passes on | zoom, as before |

Where it can't be told, the settings page says so. On Wayland a compositor may send a free-spinning wheel's part notches in points, and those would pan.

Windows can say more through its raw input, but reading it takes `unsafe` Win32 calls, which this project avoids. So it is left out here.

## How

`scrolling.rs` holds the choice and sorts each scroll before egui sees it; the views only read how far to pan and how much to zoom. Nothing is redrawn that a middle-button pan wouldn't redraw: only the camera moves.

No new dependency, no change to a vendored crate, and no file format change.

## Checks

New tests cover panning, zooming, the pinch, Shift in 3D, the Family Editor, the setting, and a Mac's smoothed wheel, which still zooms. Clippy, the format and the translation check pass. The core is unchanged. Nobody has tried it on a real Mac or Wayland trackpad yet, so a try is welcome.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5YQxR4RVQSHeRrFvN
