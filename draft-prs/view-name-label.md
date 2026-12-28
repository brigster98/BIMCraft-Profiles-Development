<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A plan shows its view's name in a small label at the bottom left of the canvas. A section or an elevation showed its name there too, but written into the drawing in the drawing's own lettering: larger, further in from the corner, and with no label behind it. With the floating cards layout it sat behind the view control bar and could not be read at all.

Now a section and an elevation show their name in the same label as a plan, in the same spot, in every look and both layouts.

It is one working aid, so one box in Settings turns it on or off for all of them.

![The corner of the canvas: a plan's name in its small label, an elevation's before in large drawing lettering, and an elevation's and a section's after in the plan's label](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/view-name-label/before-after.png)

The "before" strip was taken on a screen with a larger display scale, so everything in it is bigger.

## What changes

- **The window letters a section's name itself.** `SectionOverlay::draw`, the drawing a window paints of a section or an elevation, leaves the name out, and `section_view` letters it with `BimApp::corner_name`, as a plan's canvas does. It clears the view control bar where that floats over the corner.
- **An image keeps its name.** `render::section`, `section_over` and `section_png` letter the name in the drawing as before, as an image of a plan does.
- **One box in Settings.** File > Settings > User Interface > Plans reads "Show the view's name in the corner of plans, sections and elevations" and now covers them all. The catalogs are refreshed.

## Not in it

- 3D views, drafting views, sheets and schedules show no name in the corner, as before.
- A section shown as another view's underlay no longer carries its name. Rune's section view, which isn't shipped, shows none until it letters one itself.

## Tests

- `tests/origin.rs`: a section shows its name in the corner in both profiles, floating and compact, until the box says not.
- `render.rs`: the window's drawing of a section has everything an image's has but the name.
- `section_worker.rs`: a worker's frame is held to the window's drawing.
- `view_name_shots` (ignored) writes pictures of a plan, a section and an elevation in each look and layout.

The full CI passed on every Linux and Windows job at 1b7f1f6b, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52267809008). It doesn't show green because a macOS job never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5Ckm5MbpZYAbKtLK2
