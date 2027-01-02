<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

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
- **Hidden lines:** in a view that shows them, a post under a doorway is drawn in whole lines and one under a window's sill dashed. A foundation stays dashed under both.

Nothing is stored, so the file format doesn't change.

This changes `render.rs` and `render/again.rs`, as #1428 does. Whichever goes in second is fitted to the other.

## Speed

Release builds, `draw_near_kept` at 2400 x 1600, on main at 404de135 and this PR merged with it. Each figure is the middle of three rounds' medians (nine whole draws and eighteen redraws a round), with the slowest single draw in brackets, in ms. The rounds alternated main and this PR.

| | main | this PR |
| --- | --- | --- |
| Six furnished rooms, with openings, whole | 3.6 (4) | 4.0 (5) |
| after a door moves | 3.1 (4) | 3.5 (5) |
| 480 rooms, 4,320 components, no openings, whole | 702 (848) | 668 (922) |
| after a chair moves | 24 (30) | 25 (29) |
| The same with 960 doors, 480 windows, 480 colored rooms, whole | 666 (901) | 767 (940) |
| after a chair moves | 48 (54) | 54 (65) |
| after a door moves | 45 (61) | 55 (63) |
| after a wall moves | 49 (57) | 57 (66) |
| Its area plan, which is always drawn whole | 616 (906) | 818 (961) |

The whole draws differ from round to round by up to a third. Two more rounds of the plan with openings gave 739 and 811 ms on main, 712 and 676 ms here, so those are level within the noise. The area plan is probably a little slower. Redrawing the 480-room plan with openings after an edit is 7 to 9 ms slower in every round: it draws about 8% more primitives, the gaps a click finds and the colors over the sills.

A plan drawn again after an edit keeps the gaps of the walls it doesn't redraw, and matches the plan drawn whole (tested, pixel for pixel).

## Tests

`crates/core/tests/plan_gaps.rs`: flooring and colors through doorways and windows, room colors measured at wall centers, compound layers at each detail level, doors in curved walls, replaced doors and windows, edits that change a colored room far from its windows, picking in a gap, and hidden lines, one-line beams and see-through flooring at openings. Two older tests change with the behavior: a door's gap now shows the floor's color, and a room's color is also laid over a window's sill.

Every Linux and Windows job passes in [a full run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53316407570) in our fork. macOS is untested, because no machine was free.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF95wMSPDKYV11siJfr
