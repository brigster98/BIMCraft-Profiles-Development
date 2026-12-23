<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

In the 3D view an orbit turns about the point under the pointer. That works well on a whole model, but while working on one thing, a window or a corner of a roof, each orbit swings it somewhere else in the picture and it has to be found again.

With this PR, an orbit begun with something selected turns about the middle of the selection, so what is being worked on stays where it is on screen while the model turns round it.

With nothing selected the orbit is as before. A selection that is out of the picture is passed over too, since turning about a point out of sight would swing the view away.

![A wall selected in the 3D view](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-orbit-selection/before-light.png)

![After an orbit: the wall is where it was and the model has turned round it](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-orbit-selection/after-light.png)

## How it works

- `Scene::extent_of(ids)` is the box round what the 3D scene holds of some elements, read from the boxes the scene already keeps for each element.
- `Scene::orbit_pivot(cam, ids)` is the middle of that box while it lies in the camera's picture, in front of the eye in perspective; else none.
- The 3D tab asks it once, in the frame a drag begins (`Orbit::about`), and `Orbit::navigate` turns about it, or about the point under the pointer when there is none.
- Panning, zooming, the view house and the family editor's views are unchanged.

## Speed

Nothing is built or kept for this, and nothing runs while the camera turns: the pivot is read once, in the frame the drag begins, from the boxes the scene already holds.

On the 30 storey benchmark tower (14,281 elements, unoptimised test build): 0.26 µs with one element selected, 3 µs with 100, 0.44 ms with every element selected.

## Tests

- New: `view3d_pivot_tests.rs` (2, engine) and `tests/orbit_selection.rs` (1, window: the selected wall stays within a pixel through an orbit, and swings without a selection).
- Engine: 4,884 passed, 0 failed (without the hostile sweep and the two random-edit oracles, which this PR's code can't reach: it adds no command). Separate test files: 322 passed.
- Window: 3,110 passed, 1 failed: `the_card_draws_a_section_box_s_caps_as_the_processor_does…`, on a software graphics driver in a box with no card; this PR doesn't touch that code.
- `cargo fmt --check`, clippy on 1.100 with `-D warnings`, `cargo i18n check`: clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6W3rqx5xsSjRepKmN
