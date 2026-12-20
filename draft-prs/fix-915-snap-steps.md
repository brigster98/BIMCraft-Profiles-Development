<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

When the pointer isn't near anything to snap to, BimCraft rounds the point to the nearest 10 mm. At a normal zoom that is a pixel or less and nobody notices. Zoomed in close, 10 mm is many pixels, so the pointer visibly jumps across an invisible 10 mm grid. Since drags now snap their end the way the Move tool does, dragging a small element such as a railing shows it (#915). Snaps Off (SO) didn't help, because it still rounded to 10 mm.

This PR makes the step follow the zoom: 10 mm where that is a few pixels, then 5, 2 and 1 mm as you zoom in. Revit's snap increments work the same way, getting finer as the view zooms in. Snaps Off now puts the next point exactly where you click.

At ordinary zooms nothing changes. Close up, points still land on round numbers, just smaller ones, so the pointer stops jumping.

A note on scope: the 10 mm step was a deliberate choice, and the zoom-based steps change it on purpose to match how Revit behaves. Making Snaps Off exact is a plain bug fix by comparison. If you'd rather keep the fixed 10 mm step, or make it a setting, I'm happy to split the Snaps Off fix into its own PR.

Fixes #915. Thanks to @Dom0773 for the report.

## The cause

`snap::solve` ended with `round(p)` to a fixed `STEP` of 10 mm, and `angle_step` and `wall_face_snap` rounded along a guide or a wall face to the same step, whatever the zoom. `Snaps::none()` (what SO gives) turns the snaps off but not that rounding. Since `dragged` began snapping the pointer (`snap_point_without`), the rounding shows on every drag too.

## What it changes

- `snap::step(reach)`: the step a free point rounds to. `Reach::point` is a few pixels in mm, so it already says how far the view is zoomed in. The step is the coarsest of 10, 5, 2 and 1 mm no wider than a quarter of it (about 2.5 px with the desktop's 10 px reach). A reach that is zero or not finite keeps 10 mm.
- The free point, a guide's length (`angle_step`) and a wall face's position along it (`wall_face_snap`) round to that step.
- `Snaps::round` (new, on by default) and `Snaps::off()`: no snaps, no angle steps, and a free point left where it is picked, to a micron. The desktop's SO (`Once::Off`) and Rune's use it.
- A section's or an elevation's free point (`section_snap`) takes the core's step instead of its own 10 mm.
- `docs/areas/desktop.md`: the step and Snaps Off.

The 10 mm thresholds that aren't rounding (how far a perpendicular foot or an angle guide must be from the last point) are unchanged.

## Tests

Written first and seen failing:

- `snap::tests::a_free_point_steps_finer_as_the_view_zooms_in`: 10 mm at reaches of 100 and 40 mm, 5 mm at 20, 2 mm at 8, and 1 mm closer in; a reach of 0, negative, NaN or infinite keeps 10 mm; a guide's point and a wall face's point take the same step.
- `snap::tests::snaps_off_leaves_a_point_where_it_is_picked`: a point on a wall with Snaps Off lands where it is picked, with no guide; a square step still keeps to its line; `Snaps::none()` still rounds.
- `tests::a_snap_shortcut_overrides_the_snaps_for_the_next_pick_only` (desktop): an SO click at 4033, 21 now lands there, not at 4030, 20.
- `tests::family_snaps::sketch_picks_use_the_override_then_return_to_the_family_settings` (desktop): the Family Editor's SO pick lands where it is picked too. It used to expect the 10 mm rounding.

`cargo test -p bimcraft-core` with this and the #794 fix together: 4,808 passed, 16 ignored, 0 failed. The desktop's 2,965 tests passed, apart from 7 egui_kittest tests that need a graphics adapter this build machine lacks. `cargo i18n check` passes after `cargo i18n update` (source lines moved). `cargo fmt --check` passes. `cargo clippy --workspace --all-targets -- -D warnings` passes on Rust 1.100.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF87iFKdXnaJggTkh2m
