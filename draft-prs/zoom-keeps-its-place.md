<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Zooming with the wheel should leave the spot under your pointer where it is. On a display scaled to 125% or 150%, as most laptops are, a plan or a sheet slid a little to the left on every step instead, and it added up: after zooming in and out a few times the drawing had moved with the mouse standing still.

Now the spot under the pointer stays put at any display scaling.

## What was wrong

A scaled display often leaves the canvas a fraction of a point wide or high. `View` places the drawing by the canvas's size in whole points, while `Canvas::hold`, which zooming and panning go through, worked out the new middle from the exact size. Half the difference was lost on every frame of a zoom, always toward the top left. `hold` now takes the size from the same `View`.

Everything drawn on that canvas had it: plans, ceiling plans, sections, elevations, drafting views and sheets. The 3D view and the Family Editor work out their own zoom and are unchanged.

## Tests

- A new window test zooms in and out 20 times on a canvas 1280.7 by 800.7 points and checks the point under the pointer. Without the fix it slid 17 points; with it, it stays.
- Tried by hand in the real window, with the same fix written slightly longer, five wheel steps in and five out, three times over: a plan at 125% and 150%, with and without the Dimension tool, and a section and a sheet at 150%. The corner under the pointer stays put. On main it slid 16 pixels each time at 150%.
- The window's zoom, wheel and pan tests pass (156 passed). Format, Clippy on 1.101 for the window's crate and the translation check are clean.
- The full CI passed on every Linux and Windows job at 809a5d8e, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52219489375). It doesn't show green because of its macOS jobs: one never got a machine, the other ran into the 2 hour limit.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6JpRtPC9m8KFNZD6k
