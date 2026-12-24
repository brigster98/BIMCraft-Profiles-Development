<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A 3D view is lit from over the viewer's shoulder, so the light turns with the camera: a wall is bright from one side and grey from the other, and no picture says where the sun is.

With this PR a 3D view chooses its light in Graphic Display Options: from the viewer as before, from a fixed direction that stays put on the building, or from the sun for a date and a time at the project's place. Each view keeps its own, so a sun study is a few views side by side.

Nothing changes for a view that doesn't choose. Cast shadows are not in this PR; they will read this same light.

![Lit by the sun on 21 June at 16:00](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-light/2-sun-june-4pm.png)

![The same view turned to the shaded side: the light stays on the building](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-light/3-sun-shaded-side.png)

![The Lighting rows in Graphic Display Options](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-light/4-dialog-light.png)

## How it works

- `view3d/light.rs` holds it: `Light` (what a view stores: `viewer`, `{azimuth, altitude}`, `{date, time, utc_offset_minutes?}`), `Lit` (the light worked out: the viewer's, or a vector) and `Shade`, one formula in place of the three copies in `view3d.rs`, `view3d/caps.rs` and `gpu.wgsl`.
- The viewer's light is bit for bit what it was (a test compares the old formula). Under a light that stands in the model, a face loses up to 10% as it turns its back, so two shaded walls at a corner are still two tones.
- A fixed light is measured from project north, so it reads against the plan. The sun comes from `sun.rs`, turned to project north through the site's own conversion.
- The clock is never taken as UTC: without an offset it is the place's longitude to the nearest hour, the command's reply says which was used, and the dialog shows it beside the time (`UTC-3`) to be changed for daylight saving time.
- While the sun is down the view is lit from the viewer and the dialog says so. With no place set, the sun's row is greyed with the reason and a button to Location; the command refuses it with what to do.
- `graphic_display_options` takes `light`; the file says it only when it isn't the viewer's, and no format number changes: an older build leaves it out and lights from the viewer.
- A section's picture and a family's 3D view keep the viewer's light.

## Speed

The light is one vector a frame: a uniform on the card, and the processor already shades each triangle each frame. Turning the camera rebuilds nothing, and neither does changing the light: the card keeps its mesh and is handed the light as it draws (a test holds the same mesh through three changes of light).

Six turns of the 20 storey sample tower, drawn by the command line: 3.69 s with the viewer's light, 3.60 s with a fixed light, 3.75 s with the sun. The new lights cost nothing that shows.

## Tests

- New, all passing: `view3d_light_tests.rs` (7, engine: the viewer's light bit for bit, a fixed light still while the camera turns, shaded faces told apart, the sun in Paris and São Paulo, with the site turned and at the 180th meridian, the sun down, no place, file, undo and refusals); `the_card_lights_a_view_from_a_light_in_the_model_as_the_processor_does` (card against processor, lit and shaded sides, parallel and perspective); three dialog tests in `tests/display.rs`.
- Three payloads added to the hostile sweep.
- Engine: 4,889 passed, 0 failed (without the hostile sweep and the two random-edit oracles). Separate test files: 322 passed.
- Window: 3,113 passed, 1 failed: `the_card_draws_a_section_box_s_caps_as_the_processor_does…`, on a software graphics driver in a box with no card; it fails there on main's code too.
- `cargo fmt --check`, clippy on 1.100 with `-D warnings`, `cargo i18n check`: clean.
- The hostile sweep passed (run at d33c484b; the two commits after it add no command code).
- ca46e1e5 adds one fix to the card and its test (`another_light_draws_the_surfaces_again_though_mesh_and_camera_stay`, seen to fail before the fix): a light handed to the card with the mesh and the camera it had already drawn left the surfaces lit by the light before until the camera moved. The card's light tests and the dialog's pass on it, and clippy, fmt and i18n are clean; the whole suites were run at the commit before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6W3rqx5xsSjRepKmN
