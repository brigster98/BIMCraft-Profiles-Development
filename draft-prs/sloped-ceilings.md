<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A ceiling today is one level sheet. A vaulted living room or a tray over a bedroom can't be drawn as a ceiling at all.

With this change each edge of a ceiling can rise at its own slope, the way a hip or gable roof's edges do. Slope two opposite edges for a vault, all of them for a hip, give them different slopes for a lopsided one, and set a height where the slopes stop to make a tray.

It is one ceiling, not several fitted together: change a slope and the ridges, the area and the section all follow. A ceiling nobody slopes stays exactly as it was.

![A vault, a tray, an L-shaped hip and a vault with two different slopes, each one ceiling](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sloped-ceilings/shapes.png)

*A tray, a vault, an L-shaped hip and a vault with two different slopes, each one ceiling*

![Edit Slopes in the ceiling plan](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sloped-ceilings/edit-slopes.png)

*Edit Slopes: click an edge to slope it, then type its slope as degrees or as a pitch*

## What changed

- **Edit Slopes**, on a selected ceiling's tab and its right-click menu, opens the ceiling plan. Click an edge to slope it, click it again to make it upright. The options bar has the slope, Slope All Edges, Make Level, Flat Top At and the peak height. Finish or Esc leaves it.
- `ceiling` and `modify` take `slopes` (one number for every edge, or one for each) and `flat_at` (the height over the level where the slopes stop). `edit_boundary` takes a slope on each line. The ceiling's height is its underside at the sloped edges.
- Ridges, hips and valleys are drawn in the ceiling plan. Sections, 3D views, areas, volumes, spot elevations, things hung from the ceiling and IFC export all use the real slopes, and a sloped ceiling in an IFC file comes in with its slopes.
- The solving is the roofs' own. The shape is kept, so turning the camera or moving a level never works it out again.
- A slope that can't reach part of a room is refused with a message that says why, and nothing changes. So are slopes that would stand apart where they meet, with the edges they rise from.

## Good to know

- The file format goes to 42, since an older version would show these ceilings level. 41 is #1156's; an older file needs no change.
- A pipe or duct routed through the ceiling void stays over the highest point of a sloped ceiling.
- A ceiling that follows a room's walls has to be disconnected from them before it can slope.
- Where a sloping wall has a jog: for a chimney breast, leave its own edge upright. For a bay, draw the ceiling straight across and give the bay its own ceiling. A single slope over a room with a bay works as it is, level in the bay.
- A tile grid isn't drawn on a sloped ceiling, and its properties say so; a material's pattern is drawn. Walls don't trim to a sloped ceiling.
- When it meets #1155 (room finish areas), the ceiling finish needs a small join to count along the slope.

## Tests

New engine and window tests cover each shape, openings, undo, mirrored and edited boundaries, areas checked by hand, and the kept shapes. On the newest main, 422 engine tests around ceilings, imports, routing, stairs, revisions and formats and 228 window tests around slopes, ceilings and properties pass, and a file exported with each shape comes back in with the same slopes. The IFC export passed IfcOpenShell's checks with no problems on an earlier version, before main was merged in. The full CI passed on every Linux and Windows job at 1622c4c9, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52145076631). It shows red because its macOS jobs never started, for want of a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6D3eioSKMwNc19VYp
