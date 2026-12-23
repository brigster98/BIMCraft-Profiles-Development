<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Plans, sections and elevations can be duplicated, but a 3D view can't. And the default 3D view never stores how it was turned by hand, so there is no way to keep a good angle: the next orbit loses it.

With this PR, Duplicate works on a 3D view: in the Project Browser's right-click menu, on the View tab and with DP. The copy is taken as the view is looked at on screen, so it opens at the same angle and zoom, with the same section box, graphics and display options.

That gives saved viewpoints: turn the model to a good angle, duplicate, and that angle is kept under its own name, ready for a sheet.

![The Project Browser's right-click menu on a 3D view, with Duplicate and Duplicate with Detailing](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-duplicate-view/menu-light.png)

*Right-click a 3D view in the Project Browser: Duplicate and Duplicate with Detailing*

![The copy open in its own tab at the same angle, listed under 3D Views](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-duplicate-view/copy-light.png)

*The copy opens in its own tab at the angle the source was left at*

## How it works

- `duplicate_view` now takes a 3D view. `{3D}` or `3D` names the default one, which needn't have been made yet and isn't made by copying it.
- The copy has the source's camera, projection, section box, graphics, display options, background and work plane. It is named `<view> Copy 1`, or as `name` says.
- `mode: "detailing"` copies the view's 3D dimensions as the copy's own. `dependent` is refused with a message, and the Browser doesn't offer it.
- A new optional `seen` says where the source is looked at from now: `{eye, target}` in perspective, or `{azimuth, elevation, target, height}` for a parallel view. The window passes its on-screen camera (`BimApp::duplicate_3d`). Without `seen`, the copy stands where the source is stored.
- One command, so one step to undo.

## Files

No new fields: the copy is an ordinary 3D view. The format number stays as it is.

## Speed

Nothing in how a view is drawn changes, so opening, turning and editing a 3D view cost what they did. A copy is one small element: on the 20-storey sample (`highrise`, release build, command line), `duplicate_view` of the 3D view takes about 2 ms, the same as duplicating a plan. Drawing the copy takes what drawing its source takes (637 ms against 677 to 691 ms for a 1600 x 1000 picture on the processor). Turning the camera in the copy rebuilds nothing: it is the same scene path as any 3D view.

## Not in this PR

- Duplicating schedules and sheets.
- A dependent 3D view.

## Tests

At cf2f0921: 4,887 engine tests, the hostile-input sweep and 282 separate engine checks pass (18 engine tests are marked ignored; the two random-edit oracles of the 3D scene, which CI runs, were not run here); 3,105 window tests pass, and seven fail only for want of a real graphics card here. New: five engine tests (`view3d_duplicate_tests.rs`) and two window tests (`tests/planviews.rs`). Clippy 1.100 and `cargo i18n check` are clean. The quick engine tests and the whole window suite ran at 198b8c2a; after the small second commit the changed tests, the plan view window tests and the hostile sweep ran again.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6W3rqx5xsSjRepKmN
