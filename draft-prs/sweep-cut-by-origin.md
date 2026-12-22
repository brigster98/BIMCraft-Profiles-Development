<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today a door or window cuts a wall sweep wherever its opening overlaps any part of the sweep's profile. For a simple band that is fine. For a profile with more than one piece, such as a cornice with a thin strip (a taenia) hanging well below it, it goes wrong. A window that reaches only the low strip also cuts away the whole cornice above it.

With this PR, an opening cuts a sweep only where the sweep's origin line runs through the opening. Every piece of the profile belongs to one sweep, so it is cut everywhere or nowhere. If the origin passes above a window, the whole sweep runs on over it. If the origin runs through the window, every piece stops at the jambs, and returns there if returns are on. Doors are the one exception: they always stop a baseboard.

The payoff is that a cornice stays whole over the windows below it, and you can tell where a sweep will be cut by looking at one line, its origin.

## What it changes

- `walls::sweeps::origin_crosses` decides whether a door's or window's hole cuts a sweep. It uses the origin's height for a horizontal sweep, and its station along the wall for a vertical one. It no longer uses the profile's whole extent.
- An origin set exactly on a head runs on whole, even when the profile hangs into the opening. `OPENING_EDGE` (0.15 mm) keeps a rounding error from splitting it. A sweep splits once its origin is further inside than that. The jambs of vertical sweeps work the same way.
- Doors always stop a baseboard. A door's hole counts down to the floor it opens onto, whatever the door's sill. That floor is the highest level at or below the door's bottom, but never below the wall's foot. So a baseboard at the floor, or a little above it, stops at every door, including doors whose sill raises the opening. A door high in a two-storey wall leaves the lower storey's sweeps whole. Windows keep the plain origin rule.
- `sweeps::pieces` takes the origin. Every caller passes it: the build, the mitre check in `meeting`, the end grips in `sweep_ends`, and quantities. So the 3D view, plans, sections, IFC export and schedules all show the same cut.
- `docs/areas/levels-walls-roofs.md` describes the rule.

A note for #951 (sweep import): an imported baseboard that runs on across a door threshold is now cut at the door, so #951's face-area check will reject those rebuilt sweeps until it allows for this. Whichever of the two lands second should adjust for it.

One-piece profiles change in two edge cases. A profile that hangs into an opening while its origin stays outside it now runs over the opening. A profile whose origin runs through an opening while its shape stays clear of it is now cut there.

## Pictures

This is a made-up test: a cornice 2600 mm up, with a 40 × 50 mm strip 400 mm below it. The windows' heads are at 2400 mm, so the windows reach only the strip.

Before: the cornice is cut and returned at every window.

![The cornice cut and returned at a window it passes over](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sweep-origin/before-window.png)

After: the origin is at the cornice and passes over the windows, so the whole sweep runs on.

![The whole sweep running on over the window](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sweep-origin/after-window.png)

## Tests

The first three were seen failing on main before the change. The last two hold the door rule in place:

- `wall_sweep_tests::an_opening_cuts_a_sweep_only_where_its_origin_runs_through_it`:
  - A profile hanging into a door from an origin over its head runs on.
  - A profile standing clear of the door, with its origin under the head, is cut.
  - The origin is placed on the head, 0.099 mm under it and 0.198 mm under it.
  - A baseboard at the floor is cut.
  - A profile hanging under the door's bottom edge is not cut.
- `wall_sweep_tests::a_cornice_and_a_separate_piece_below_it_run_over_a_window_its_origin_misses`: the two-piece profile runs end to end over a window. Once lowered through the window, it stops and returns at the jambs.
- `wall_sweep_tests::a_vertical_sweep_is_cut_where_its_origin_line_crosses_a_door`: the same rule along the wall, on both sides of the tolerance.
- `wall_sweep_tests::a_baseboard_always_stops_at_a_door_whatever_its_sill_and_a_window_keeps_the_origin_rule`:
  - A flush door and a door with a 150 mm sill both stop a baseboard at 0, 20 and 100 mm up, from jamb to jamb.
  - A band under a window's sill runs on, and one through the window stops.
- `wall_sweep_tests::a_door_high_in_a_tall_wall_counts_down_only_to_its_own_floor`: in a 6 m wall with a door at 3000, a band at 300 and the lower floor's baseboard stay whole, and the upper floor's baseboard stops at the door.

The whole workspace was run at this commit. The core's unit tests: 4,895 passed, 0 failed. The desktop app: 3,103 passed, and 7 failed only because the machine has no graphics card (they need one). Every other test program passed. `cargo fmt --check` and `cargo i18n check` are clean. `cargo clippy --workspace --all-targets -- -D warnings` on Rust 1.100 passes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5P8Mr5DAdPnMtEE9Z
