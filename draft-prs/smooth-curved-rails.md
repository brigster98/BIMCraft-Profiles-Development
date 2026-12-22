<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

On a curved or circular stair, a railing's rails were built as a chain of straight pieces, about one per tread, each closed off at both ends. In the 3D view that showed as a visibly angular rail with a line across it at every joint.

This PR makes each rail follow the stair's curve closely, with a point at least every 2 degrees, and joins neighbouring pieces into one continuous surface. Real corners, such as a turn at a landing, are still mitred with crisp edges.

The payoff: curved handrails look like one bent piece, with nothing to set up. Existing projects get it the next time they are drawn.

## Before and after

A spiral stair with a two-rail railing on each side, drawn on `main` and on this branch:

![Before: rails in straight pieces with a line at each joint. After: each rail one smooth curve](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/curved-rails/curved-rails-before-after.png)

## What it changes

- **The curve is finer** (`stairs.rs`). The walk line of an arc flight or a spiral gets a point at least every 2 degrees (`WALK_STEP`), where an arc flight had one per tread. A railing follows the walk line, so its rails do too.
- **The rail is one surface** (`railings/path.rs`, `stretches`). Where a rail turns a little while it climbs, the sections at the ends of two neighbouring stretches differ by a hair, so each stretch was closed with its own end caps. When the two sections differ by no more than a tenth of the profile's size, both stretches now use one shared section halfway between them. The rail is then a closed mesh with only its two real ends. A real corner differs by more, and keeps its mitre as before.
- **Edit Path opens arcs** (`stairs::railing_curves`, `sketch.rs`). Edit Path on a curved stair's railing now opens as arcs, each up to half a turn, where it used to open as one line per tread.

Speed: on 30 stacked spirals and a multistorey arc flight, all with railings, building them took 1.04 to 1.22 s of CPU before and 1.10 to 1.22 s after (three runs each, optimised build), so no measurable change.

No command, parameter or file format changes. The stair's own treads and sides are drawn as before.

## Tests

New, in the core:

- `a_rail_up_a_curve_is_one_smooth_piece_with_no_seams_at_its_facets`: a rail up a helix has only its two ends closed, every edge is shared by exactly two triangles, and the profile keeps its width.
- `a_rail_round_a_circular_or_curved_stair_is_one_fine_smooth_curve_at_its_own_radius`: on a spiral and an arc flight, both sides, no step of the rail turns more than 3 degrees.
- `a_curved_railing_s_path_is_redrawn_by_its_arcs_not_by_its_facets`: Edit Path's lines on an arc flight, a spiral and a straight flight.

At this branch's tip, on Linux:

- `cargo test -p bimcraft-core --lib`: 4,893 passed, 18 ignored, with the hostile-parameters sweep included.
- `cargo test -p bimcraft-core --test "*"`: 322 passed, 1 ignored.
- `cargo test --workspace --exclude bimcraft-core`: 3,846 passed, 21 ignored, 1 failed. The one is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, on a software graphics adapter. It fails the same way on `main` (77029ecb) on the same machine.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` (Rust 1.100.1) and `cargo i18n check`: clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6yqCZ8y3YJ2aEHatg
