<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today a floor plan also shows cabinets that stand on the floor above. Put a vanity upstairs and its outline appears on the main level's plan, in the middle of whatever room is under it. Windows and generic models that start at the upper floor do the same.

This PR changes that: a plan shows only what belongs to its own storey. Things hung below the upper floor, such as wall cabinets, still show as they did.

The payoff is that a house with cabinets on two floors prints clean plans, with nothing to hide by hand.

![A made-up two-storey plan: Level 1 before with the upstairs cabinets drawn on it, Level 1 after without them, and Level 2 where they stand](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/floor-above-plan/plan-before-after.png)

## What changed

A plan's view range tops out at the level above unless it says otherwise. The two checks for what shows over the cut plane counted something starting exactly at that top as inside the range. Now it has to start below the top.

- `render.rs`: `over_cut` (casework, generic models) and `opening_over` (doors and windows over the cut).
- `docs/areas/views-and-graphics.md`: the rule, in the view range section.

The similar `bottom <= r.top` in `plan_filter` stays as it is: it is the first sieve for beams, columns and runs, and a beam under the floor above, whose line lies on that level, still has to show dashed overhead.

No command, parameter or file format changes. A plan whose range is given a higher top still shows what stands under it.

## Tests

`a_plan_leaves_out_what_stands_on_the_floor_above` puts a cabinet and a window at Level 2's height and a cabinet hung below it. The first two are gone from Level 1's plan, the hung one stays, and Level 2's plan still shows its own cabinet.

The whole suite was run on main 77029ecb with this change. The engine's unit tests pass (4,891, with the long sweeps), and so do its integration tests and the command line's, plugins' and importers' tests. The desktop passes 3,109 with one failure, `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which also fails on main on a machine with only a software graphics adapter. `cargo fmt --check` and `cargo i18n check` are clean, and clippy (Rust 1.97) reports nothing in the changed lines.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6q94o2qf7ZXu8cSA8
