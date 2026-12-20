<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today, when you place a wall sweep in a section or an elevation, every move of the cursor works out the exact length of both faces of every wall in the model, including how they join at corners, before checking whether the cursor's ray even reaches that wall. On a model of 900 walls that cost **8.6 ms per frame**, and it grows with every wall added.

This PR does the cheap checks first: whether the ray crosses a face's plane, and whether it crosses within the wall's height. It then tries those faces nearest first, working out a face's length only until it finds the one the ray meets.

The pick is exactly the same as before. One ray past 40 walls in a row now works out 1 or 2 face lengths, where it used to work out 80.

## What changed

- `walls::sweeps::wall_on_ray`: every face the ray crosses within its wall's height becomes a candidate, with its `t` along the ray. The candidates are sorted by `t` with a stable sort, so ties keep the old order. Each face's run (`face_line_in`) is worked out in that order, and the first one that reaches the crossing wins. The old code kept the smallest `t` that passed every test, with the first one found winning a tie, so the result is identical.

## Tests

- `an_elevation_works_out_how_far_a_face_runs_only_for_the_walls_nearest_its_ray`: 40 walls one behind the other and one ray from the south. The hit is the nearest wall's interior face, and at most 2 face runs are worked out (a test-only counter). Before the change it was 80.
- The existing `wall_on_ray` tests pass unchanged: near and far faces, past a wall's end, over its top, at a corner's join, and hidden walls.
- `cargo test -p bimcraft-core`: 4,807 passed, 0 failed (with the profile outline cache branch merged in as well).
- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings` (Rust 1.100): clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8g5AdwEnmZ1uxN9X4
