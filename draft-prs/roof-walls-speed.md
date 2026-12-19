<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today, when a wall's top is attached to a roof, BimCraft rebuilds that whole roof every time anything asks how tall the wall is. That includes the roof's pieces, its openings and its planes. While a 3D view is built, that question is asked thousands of times: by joins, by bounds and by every piece of the wall's solid. A house with 98 walls attached to its roofs took **31.7 seconds** to show its 3D view ("Building 3D view…").

This PR keeps each roof's worked-out pieces, and each attached wall's height, until the model changes. Any edit clears both, so walls still follow a roof that changes.

The same house's 3D view now builds in **0.36 seconds**, about 90x faster. Models without attached walls are unchanged.

## What changed

- `walls::Bound::of`: a roof's convex pieces and the plane over each, from below or above, come from `Derived::roof_bound`. That is kept by roof and side until the elements' token and version, or the types, change, the same way `Derived::framing` is.
- `walls::heights`: an attached wall's lowest base and highest top, measured at 99 points against what it is attached to, come from `Derived::wall_heights`. That is keyed by everything the measurement reads (type, location line, axis, levels, offsets, height and attachments) and cleared the same way. Unattached walls and walls with an edited profile return early, as before.
- Both caches are dropped by `Derived::forget` and start empty in a copied model, like `framing`.

## Measured

`Scene::new` in the engine's test build (opt-level 2, 4 cores):

| Model | Before | After |
|---|---|---|
| A 290-element house, 136 walls, 98 of them attached to 27 roofs (dormers, a main roof with dormer openings) | 31.7 s | 0.36 s |
| The same house before its wall sweeps (288 elements) | 27.4 s | 0.33 s |
| The sample house (`run --sample`) | 0.05 s | 0.05 s |

Before the fix, 99% of the time was in wall solids, and stack samples put it in `walls::heights` → `Bound::of` → `Model::roof_prisms` → `roof_pieces`. After the first change it was 7.2 s, all in `heights` sampling the roof's pieces. The second change took that down to 0.36 s.

## Tests

- `a_wall_attached_to_a_roof_works_the_roof_out_once_until_the_model_changes`: asking an attached wall's top 50 times works the roof out no more times (a test-only counter in `Model::roof_prisms`), and measures the wall no more times (a test-only counter in `walls::heights`). After the roof's slope changes, the wall's top follows it, and after Undo it is back where it was.
- `walls_attached_to_a_roof_told_apart_only_by_their_location_line_have_their_own_heights`: two copies of a wall that differ only in their location line get the heights a fresh model gives each, since the height key must name everything the measurement reads.
- `cargo test -p bimcraft-core`: 4,807 passed, 0 failed (library 4,486, plus `tests/`).
- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings` (Rust 1.100): clean. `cargo i18n check`: clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8g5AdwEnmZ1uxN9X4
