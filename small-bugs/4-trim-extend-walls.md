<!-- title: Trim/Extend Single and Multiple Elements work on walls (fixes #676) -->
## In short

Trim/Extend Single Element and Trim/Extend Multiple Elements only worked on detail lines. Picking a wall was refused with "is not a detail line", so stopping one wall at another meant dragging its end by hand.

With this PR both tools take straight walls, trimmed or run on to a wall, a grid or a detail line. The other walls around it stay where they are, and so do the wall's doors, windows and trim.

Fixes #676.

![Left: before. Right: the long wall trimmed at the short one.](https://raw.githubusercontent.com/brigster98/bimcraft-profiles-development/pr-assets/small-bugs/trim-extend.png)

Left: before. Right: the long wall trimmed at the short one.

## What it changes

- `trim_extend` takes straight walls in `ids`, beside detail lines, and the two can be mixed in one go.
- The end that moves is the one past the boundary; the part you picked stays. Walls that met the moved end aren't pulled along with it.
- When the wall's start moves, its openings, vertical sweeps, hand-placed curtain grid lines and the components on its faces keep their places in the building.
- In the plan, the second pick of Trim/Extend ignored a click on a wall without saying anything; it now takes walls and detail lines, and not the boundary itself.
- The ribbon lit both the Single and the Multiple button whichever was on; only the one in use lights now.
- It refuses, saying why: a curved wall, a wall with an edited profile, a wall that never meets the boundary, and a trim that would cut off a door, a window or a vertical sweep.
- `docs/areas/views-and-graphics.md`.

## Tests

In `line_tests.rs`, `trim_extend_brings_walls_to_a_boundary_and_leaves_the_walls_round_them_be` and `what_is_on_a_wall_stays_in_place_as_trim_extend_moves_its_start`, with one each for edited profiles, vertical sweeps and curtain wall grid lines; in the desktop, `trim_extend_single_element_trims_a_wall_to_the_wall_picked_first`. Written first and seen failing.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF63MVn1KDMUUFxGtuX
