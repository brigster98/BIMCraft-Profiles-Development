<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today, a wall sweep works out its profile family's outline again every time it needs it: for each piece between openings, for each end, for its extent, for its check, and on every redraw. With a profile whose formulas take real work, this adds up. One room's four sweeps worked the same outline out **24 times**.

This PR keeps each profile type's outline until the project's families change, and shares it between the model's copies, as component shapes already are (`Derived::shapes`).

The same room's sweeps now work the outline out **once**. Editing the profile, or undoing that edit, changes every sweep as before.

## What changed

- `Derived::profile(families, family, type)` keeps each `(family, type)` outline as `Result<Arc<Vec<Region>>, String>`. It is keyed by the families' `Identity`, so any change to the families (a `DerefMut` on `Shared` detaches while an identity exists) means the outlines are worked out again. The outline is worked out outside the lock. A poisoned lock falls back to working it out. The cache is shared by the model's copies through an `Arc`, like `Derived::shapes`, and holds at most 4,096 outlines; past that it is cleared all at once.
- `Model::profile_outline` wraps it. The wall sweep check, `extents`, `mesh` and `sweep_ends::profile` use it. `Family::used_profile` (a nested sweep in the family editor, with no model) is unchanged.

## Tests

- `a_sweeps_profile_is_worked_out_once_until_the_families_change`: four walls' sweeps, drawn twice, work out the outline at most once (a test-only counter in `profile_regions`); before the change it was 24 times. Then `family {types: {Small: {Depth: 400}}}` makes the sweep stand out further, and `undo` brings it back.
- `cargo test -p bimcraft-core`: 4,807 passed, 0 failed (with the wall hover branch merged in as well).
- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings` (Rust 1.100): clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8g5AdwEnmZ1uxN9X4
