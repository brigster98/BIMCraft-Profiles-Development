<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #992** (openings cut a sweep only at its origin). Please take that one first. The diff here includes its commits until it lands.

## In short

Today only doors and windows cut a wall sweep, and always as a rectangle. A band across an arched window stops well short of the arch, and a band across a niche runs straight over the hole.

With this PR, a sweep is cut by the wall's real voids, whatever made them: a window's or door's own void, a niche or a drain placed on the wall's face, or a shape cut into the wall with Cut Geometry. Each void cuts in its own shape.

The payoff is that trim follows the wall you see. A band meets an arch where the arch really is, and stops at each side of a niche.

## What it changes

- `walls/sweeps/voids.rs` follows the sweep's origin line, 1 mm inside the wall's face, through each void's solid. The sweep is cut where the line is inside one. A niche in the other face never reaches that line, so it leaves the sweep whole.
- The origin rule and its edge tolerance are the same as for plain doors and windows.
- A door or window whose family has its own void uses the void in place of its rectangle, as the wall's solid already does. A door still always stops a baseboard, even when its void starts at a raised sill or above a threshold.
- Vertical sweeps follow the same rule up the wall. Curved walls work too.
- The voids are worked out once per wall, not once per sweep. On a 40 m wall with 20 arched windows and 5 sweeps, the sweeps take 1.6 ms of a 116 ms scene in a test build. Walls without voids take the same time as before.

## Pictures

Before: the upper band stops short of the arch, and the lower band runs across the niche.

![The upper band stops short of the arch, and the lower band crosses the niche](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sweep-voids/before.png)

After: the upper band meets the arch, and the lower band returns at each side of the niche.

![The upper band meets the arch, and the lower band stops at each side of the niche](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sweep-voids/after.png)

## Tests

- `a_windows_own_void_cuts_a_sweep_in_its_shape_not_its_rectangle`: an arched window cuts a band to its full width low down, to the arch's width higher up, and not at all over the arch. A vertical sweep stops at the arch as well.
- `a_niche_cuts_the_sweep_on_its_own_face_and_leaves_the_other_faces_whole`
- `a_void_cut_into_the_wall_with_cut_geometry_cuts_its_sweep`
- `a_door_with_its_own_void_still_stops_a_baseboard_under_a_raised_sill_or_a_raised_void`
- `a_windows_own_void_cuts_the_sweep_of_a_curved_wall`
- Unit tests in `voids.rs` for following a line through a solid.

The core's unit tests: 4,902 passed, 0 failed. The core's integration tests (322) passed one commit earlier. `cargo fmt --check` and `cargo i18n check` are clean, and Clippy (Rust 1.97) shows nothing new in the core.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5P8Mr5DAdPnMtEE9Z
