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
- A finish floor's level just above the subfloor no longer lets a baseboard through a door. The subfloor may be a level of its own or just the wall's base. A baseboard that stands on it and reaches over the finish floor stops at that floor's doors, even with a raised sill, as long as the subfloor lies less than the baseboard's own height below the finish floor. A band whose origin is lower still runs on, even where it crosses the floor line.
- One rare case is left: with two levels below a raised sill, a baseboard on the lower level that doesn't reach the upper one runs through the door.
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
- `a_baseboard_on_the_subfloor_level_stops_at_a_door_over_the_finish_floor_level`: a plain door and one with its own void, with the baseboard at four heights. A strip wholly under the finish floor runs on.
- `a_band_under_an_upper_door_runs_on_even_where_it_reaches_over_that_floor`: bands at six heights with one floor level, then with a subfloor's level added.
- `a_baseboard_at_a_walls_foot_under_the_finish_floor_level_stops_at_its_doors`: the wall's base 20 mm under the only level, with a flush door and one with a raised sill.
- Unit tests in `voids.rs` for following a line through a solid.

The core's unit tests: 4,905 passed, 0 failed. The core's other test programs: 322 passed, 0 failed. The 58 desktop tests that touch sweeps, fascias, profile alignment and the 3D tools pass; the rest of the desktop suite wasn't run on this branch. `cargo fmt --check`, `cargo i18n check` and Clippy (Rust 1.100, whole workspace) are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5P8Mr5DAdPnMtEE9Z
