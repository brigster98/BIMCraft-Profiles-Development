<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1219.** The diff here includes its commits until it merges.

## In short

A project starts with two railings, both for a house. Someone drawing a public building has to stack every guard, handrail and bracket by hand first, and draw a ramp's railings after the ramp.

The starter library now offers eight railings for public buildings: guards of pickets, glass, wire mesh and perforated panels, a pipe railing, and handrails for a wall, a wide stair and a ramp. A ramp or a stair can be made with the railings it needs in one step, a curb along a ramp's open edge included.

## Pictures

![Four guards side by side: pickets, glass, wire mesh and perforated panels](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-starters.png)

The four guards, each with its handrail.

![A ramp with a handrail and a curb on its open side and a handrail on the wall](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-ramp.png)

A ramp made with its railings: a handrail and a curb on the open side, a handrail on the wall.

## What changes

- Eight railing types and a perforated metal in the starter library. New projects don't start with them.
- `ramp` and `stair` take `railings: {type, wall_type, …}`, the settings `railing` takes. `railings: true` is as before.
- A panel may be welded wires in place of a sheet (`mesh`: how thick, and how far apart each way). Edit Railing has it under the panel's Shape.
- 3D views and IFC show each wire; a plan shows the sheet they stand in. The wires are kept with the railing's other pieces, so turning a 3D view makes none of them again.
- File format 55. An older build would draw a solid sheet in place of the wires, so it says the file is newer. Older files open unchanged.

## Checked

- New tests: a ramp with its railings in one step, each type on a stair, a ramp and a line of its own, and the mesh's wires inside the panel they replace.
-
- The full CI passed on every Linux and Windows job at 6f59f66b, #1221's last commit, which holds all of this one, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52238365431). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
