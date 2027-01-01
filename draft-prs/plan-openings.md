<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Draft: it works. [The full tests](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53192969591) of the last commit are still running in our fork._

## In short

Today a plan paints a white patch over every door and window. On an area plan, or a plan with room colors, the color stops at each doorway and leaves a white block. Flooring stops there too.

With this PR, the wall is cut away at its openings and nothing is painted in its place. An area's color covers everything inside the area, and flooring runs through a doorway.

Area plans print clean, with no white blocks to explain.

## Before and after

![The same area plan twice: white blocks at the doors and windows, and the color running through them](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/plan-openings/before-after.png)

## What it does

`render/gaps.rs` finds the gaps that doors, windows, voids and upright reveals leave in each cut wall. The wall's fills, layers, framing and outline are cut by them, where a patch of paper used to cover them.

- **Doorways:** area colors, room colors and flooring show through.
- **Windows:** the wall goes on under the sill, so it still hides the flooring. Area and room colors are laid over it, since they lie over the building.
- **Ceiling plans**, and doors in glazed (curtain) walls, keep their openings covered, as before.
- **Phases:** where a new door or window replaces one taken down, the infill and the old one's lines are cut by the new opening.
- **Floor edges:** where a floor stops inside a wall, its edge now shows as a line across the doorway. The patch used to hide it. The sample house's front door has one.
- **Picking:** an opening's gap is kept as an unseen shape under everything, so a click in it still takes the door or window, and Tab still reaches the wall.

Nothing is stored, so the file format doesn't change.

This changes `render.rs` and `render/again.rs`, as #1428 does. Whichever goes in second is fitted to the other.

## Speed

Release builds, `draw_near_kept` at 2400 x 1600. Each figure is the middle of three rounds' medians (nine whole draws and eighteen redraws a round), with the slowest single draw in brackets, in ms. The rounds alternated main and this PR.

| | main | this PR |
| --- | --- | --- |
| Six furnished rooms, with openings, whole | 1.8 (2.8) | 1.8 (2.7) |
| after a door moves | 2.1 (2.9) | 2.1 (3.1) |
| 480 rooms, 4,320 components, no openings, whole | 122 (137) | 103 (164) |
| after a chair moves | 18 (23) | 15 (25) |
| The same with 960 doors, 480 windows, 480 colored rooms, whole | 141 (176) | 149 (194) |
| after a chair moves | 64 (76) | 67 (102) |
| after a door moves | 68 (82) | 66 (103) |
| after a wall moves | 63 (84) | 67 (102) |
| Its area plan, which is always drawn whole | 136 (197) | 161 (197) |

The machine is a shared one and the rounds differ from each other by up to a third, so small differences here are noise. The area plan's is probably part noise and part real: it draws about 9% more primitives, the gaps a click finds and the colors over the sills.

600 components with 240 of them imported meshes of 20,000 triangles, in two rounds: 10.5 and 11.1 ms on main, 11.5 and 10.4 ms here. After a mesh moves: 4.8 and 5.1 ms, 5.2 and 4.9 ms.

A plan drawn again after an edit keeps the gaps of the walls it doesn't redraw, and matches the plan drawn whole (tested, pixel for pixel).

## Tests

`crates/core/tests/plan_gaps.rs`: flooring and colors through doorways and windows, room colors measured at wall centers, compound layers at each detail level, doors in curved walls, replaced doors and windows, edits that change a colored room far from its windows, and picking in a gap. Two older tests change with the behavior: a door's gap now shows the floor's color, and a room's color is also laid over a window's sill.

[A full run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53192969591) of the last commit, a speed change, is still going in our fork. In [the run before it](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53155951270) every Linux job passed. On Windows the core tests reached the job's time limit with 6,756 of 7,151 done and none failed, and the rest passed. macOS is untested, because no machine was free.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF95wMSPDKYV11siJfr
