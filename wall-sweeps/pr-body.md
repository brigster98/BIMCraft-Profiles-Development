<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

This PR adds profile families: a new family category whose content is a closed 2D cross-section with parameters and types, like any family. It also adds wall sweeps, which are the first thing to use them in a project. Fascias, gutters and reveals can be built on the same profiles later. The design was discussed on Discord.

This is new code, written from scratch. It does not reuse #728.

## Profile families (`family/profile.rs`)

- New category: `category: "profile"`. The family's `profile` holds sketch lines (the same `FormLine`s forms use), and their coordinates can be formulas of the family's parameters. Each type sizes the profile.
- Orientation: the origin sits on the host face. +x points away from the host and +y points up.
- A family Sweep can use a nested profile family through `sweep.family: {family, type, params?, offset?, angle?, flip?}`, as an alternative to drawing its own profile lines. This was listed as left out in `docs/areas/families.md`.
- `check_profiles` enforces the rules. A profile family has no forms, symbols, connectors, nested instances or component options. Every type must build a closed profile with area, and errors name the type. A sweep's profile must be a nested profile family with an existing type, and it may only set parameters the profile has.
- Renaming a parameter or the family carries through to every place the profile is used.
- A profile family is never placed as a component on its own: `Model::check` refuses it, and the desktop's Component tool and its type selector leave profiles out.
- The Family Editor keeps a profile family's outline, through undo too, so opening one there and loading it back doesn't lose its lines. Edit Sweep on a family Sweep that uses a profile family finishes with no profile drawn, and the sweep keeps its family.

## Wall sweeps (`walls/sweeps.rs`)

- `Wall.sweeps` holds a list of `{profile, type, face?: exterior|interior, height, offset?, flip?, material?}`. Each sweep is a part of its wall (`HasPart`, like a type's layers), with its own id and GUID; commands name a sweep by its index, its id or its GUID.
- `wall_sweep {walls, profile, type, …}` adds the same sweep to each wall listed and reports each wall's index. `wall_sweep_remove {wall, sweep}` removes one. `wall_sweep_set {wall, sweep, profile?, type?, face?, height?, offset?, flip?, material?, along?}` changes a placed sweep, as Revit's Wall Sweeps properties do (Offset From Wall is `offset`, Offset From Level is `height`), and the sweep keeps its id and GUID.
- A sweep never floats. `wall_sweep` and `wall_sweep_set` refuse a horizontal sweep whose profile misses the wall's height, wholly above its top or below its base (`sweeps::on_wall`). A cornice sitting on the top or a band hanging under the base still counts as on the wall. If the wall is lowered later, a sweep it no longer reaches isn't built, and the next wall's sweep stops square there instead of mitring toward it. Raise the wall again and the sweep comes back.
- A wall's edits carry its sweeps: Flip keeps each on the same face and at the same place; Mirror makes their image; Split gives each part what stands on it; Scale moves vertical sweeps and offsets as far along.
- On a wall with an edited profile (Edit Profile), a sweep is built only where the outline covers its height. A vertical sweep stops at doors' and windows' heads and sills.
- Doors and windows stop a sweep, as Revit's Cut by Inserts does. Where an opening's hole reaches the sweep's height, the sweep is built as a piece on each side, each cut square at the jamb. A sweep wholly above or below the opening runs on over it.
- Returns, as Revit's Modify Returns does. Any free end (a wall end that mitres with no other sweep, or a jamb) can return into the wall instead of stopping square: the run stops short by the profile's depth and the profile turns back to the wall face, mitred at 45°, so the return stays within the end. Each end returns at its own angle, between 0° and 180° (90° by default). Set with `returns` on `wall_sweep` (true, or `{start?, end?, openings?, start_angle?, end_angle?, openings_angle?}`) or `wall_sweep_returns {wall, sweep, start?, end?, openings?, angle?}`.
- Start and end offsets: `start_offset` and `end_offset` stop a sweep short of the wall's ends, as dragging a sweep's end does in Revit. `wall_sweep_extent {wall, sweep, start_offset?, end_offset?}` sets them. Returns move with the ends. Offsets are measured along the face the sweep runs on, which reaches past the location line at a corner's join, and Split shares them out along that face. The commands refuse offsets that leave a sweep no length. A wall shortened under them later is not an error: the sweep simply isn't built until it fits again.
- Vertical sweeps, as Revit's Vertical placement: `vertical: true` with `along` runs the profile up the face from the wall's base to its top. Both ends are square; a vertical sweep has no returns and never mitres.
- Joins follow Revit's rule. A sweep mitres with the same sweep on a joined wall when the profile, type, face, offset and flip are the same and their origins meet: the same height, with the face lines meeting end to end. In every other case the end is cut square. There is no allow/disallow join setting, matching Revit, where sweeps have none.
- The sweep is built along `face_line`, so it follows the wall's joins. The run uses `forms::sweep_run`.
- How each view draws it:
  - **3D:** a mesh owned by the wall, in its material's colour. It is never split by the wall's layers (`visibility::SWEEP`), and it also draws on walls that carry an imported shape (`imported::key` ignores sweeps).
  - **Plans:** where the cut plane crosses a sweep, its cut outline is drawn in the cut pen. A sweep below the cut plane, down to the view depth, is drawn by its footprint, seen from above.
  - **Sections:** cut like any mesh.
- `Model::check` refuses sweeps on curved, slanted or curtain walls, a profile type with no outline, out-of-range numbers, a family that is missing or isn't a profile, a missing type or material, and more than `MAX_SWEEPS` per wall.
- A wall's sweeps together make at most `MAX_SWEEP_TRIANGLES` (the same limit as a family's `MAX_TRIANGLES`). `wall_sweep` refuses a sweep past it, and a file that holds more leaves out the sweeps after the limit rather than building them.
- Library references go through `lib_refs_mut`, so renaming a profile or a material carries through to the sweeps.
- The file format change is recorded under `FORMAT` 22, which is still unreleased.

## Desktop

- **Finding it:** the Wall button on the Architecture tab drops down Wall, Curtain Wall and Wall: Sweep, as Revit's does. In the BIMCraft layout Wall: Sweep is in the Build list.
- **Place Wall Sweep** (`orbit/sweeps.rs`): in a 3D view the wall under the cursor shows the sweep a click would add, halftone, at the cursor's height on the face the cursor is on (`sweeps::preview`, the same mesh the wall will draw). The Options Bar picks the profile family and type (`sweeps::profiles`) and Horizontal or Vertical. A click runs `wall_sweep`, one undo step. In a section or an elevation the tool places on the face the cursor's ray meets first (`sweeps::wall_on_ray`), with the same preview. It only meets walls the view shows (the one under the cursor in the picture, else any the view doesn't hide), and each face as far as it really runs, past the location line at corners. The Placement panel has Horizontal, Vertical and Restart Wall Sweep: the height is kept from wall to wall until Restart.
- **Modify | Wall Sweeps** (`orbit/sweep_edit.rs`, with `walls/sweep_ends.rs` in the core): clicking a sweep selects it alone and brings the contextual tab. Vertical sweeps can be clicked too, anywhere up the face where they stand.
  - Add/Remove Walls runs the same sweep onto another wall at the same height, or takes it off a wall that has it.
  - Modify Returns shows a cutter cursor of our own and marks the free end nearest the cursor. Its Return Options (Straight Cut or Return, and the Angle) sit in the Options Bar, as in Revit, so a short window can't hide the Angle.
  - The Properties palette shows a selected sweep's own properties, as Revit's Wall Sweeps: its type as "Family : Type", Offset From Wall, Offset From Level (Distance Along Wall for a vertical one), Face, Flip and Material. Each change runs one `wall_sweep_set`.
  - A selected sweep has end grips: dragging one along the wall cuts the sweep back (`wall_sweep_extent`). As in Revit, an end can be dragged past the other one, and the sweep then runs between the two. Both ends on one point is refused.
  - Delete with a sweep picked removes that sweep, never the wall.
  - Modify Returns and Add/Remove Walls work in 3D views. In a section, their prompt says to open a 3D view.
- In the 3D view, the view house and navigation bar now move below the Options Bar when a long bar (such as Place Wall Sweep's) would reach over the house.
- New icons for the sweep tools, drawn for this PR.
- Checked in both layouts (BIMCraft and the Revit-style one), each in Light, Dark, and Dark UI with a Light Canvas.

## Screenshots

All rendered by the app itself, without a graphics card (the ignored tests `sweep_looks` and `sweep_shots`).

The Wall button drops down Wall, Curtain Wall and Wall: Sweep.

![The Wall button drops down Wall, Curtain Wall and Wall: Sweep.](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-sweeps/01-wall-drop-down.png)

Place Wall Sweep in a 3D view: the sweep a click would add follows the cursor, halftone, at its height.

![Place Wall Sweep in a 3D view: the sweep a click would add follows the cursor, halftone, at its height.](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-sweeps/02-place-wall-sweep.png)

A placed sweep mitres round the corner, and the next one shows on the return wall before the click.

![A placed sweep mitres round the corner, and the next one shows on the return wall before the click.](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-sweeps/03-corner-mitre-and-preview.png)

Vertical placement: the sweep runs from the wall's base to its top where the cursor is.

![Vertical placement: the sweep runs from the wall's base to its top where the cursor is.](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-sweeps/04-vertical.png)

Placing in a section, on the face the cursor's ray meets first.

![Placing in a section, on the face the cursor's ray meets first.](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-sweeps/05-place-in-section.png)

A sweep clicked: Modify | Wall Sweeps, with its end grips and its own properties.

![A sweep clicked: Modify | Wall Sweeps, with its end grips and its own properties.](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-sweeps/06-modify-wall-sweeps.png?v=3)

Modify Returns: Return Options in the Options Bar (Straight Cut or Return, and the Angle), and the end under the cursor marked.

![Modify Returns: Return Options in the Options Bar (Straight Cut or Return, and the Angle), and the end under the cursor marked.](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-sweeps/07-modify-returns.png?v=3)

The cutter cursor, drawn for this PR.

![The cutter cursor, drawn for this PR.](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-sweeps/08-cutter-cursor.png)

The BIMCraft layout, dark: the same tools in the Tools panel.

![The BIMCraft layout, dark: the same tools in the Tools panel.](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-sweeps/09-bimcraft-layout-dark.png?v=3)

Light, Dark, and Dark UI with a Light Canvas.

![Light, Dark, and Dark UI with a Light Canvas.](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-sweeps/10-light-dark-and-light-canvas.png)

## Left out (follow-ups)

- A per-sweep toggle to run across openings instead of stopping at them.
- Returns chosen jamb by jamb.
- Reveals.
- Sweeps on curved or slanted walls.
- IFC export and schedules.

## Tests

- `family_profile_tests.rs` (7 tests): volume, extents, offset, angle and flip, sizing by type, host formulas, save and read, and renaming a parameter.
- `wall_sweep_tests.rs` (29 tests):
  - mitres all the way round a room, and square cuts where origins don't meet
  - offset and flip
  - drawing in 3D, checked by comparing rendered pixels, including on layered walls
  - walls with imported shapes
  - a door splitting a sweep at its jambs, in 3D and in plan, with a sweep above the door running on
  - vertical sweeps; returns at an angle and ends stopped short; the face an elevation's ray meets
  - returns at a wall's free ends and at a door's jambs, their volume and staying within the wall's ends, and Modify Returns turning one back to square
  - plans: the cut outline, the seen footprint, and nothing drawn above the cut
  - save and read, renaming, and refusals
  - ids and GUIDs; flip, split, scale and mirror; edited profiles; curtain walls and empty profiles refused; a mitre only with a sweep that reaches the corner; a section's pick ignoring walls behind it
  - `wall_sweep_set` changing a placed sweep by index, id or GUID, and its refusals; sweeps that would float refused; a lowered wall leaving its sweep unbuilt and its neighbour's end square
  - offsets measured along the face past the location line, and kept through a split; a shortened wall leaving a sweep unbuilt rather than refused; a section's pick skipping hidden walls and reaching a face's full run; the triangle limit; a profile refused as a component
- `walls/sweep_ends.rs`: a vertical sweep picked where it stands.
- `editor.rs`: a profile family's outline through the Family Editor and its undo; Edit Sweep on a profile family's sweep finishing.
- `view3d_tools.rs`: Wall: Sweep shows the sweep halftone at the cursor and a click adds it, horizontal and vertical, in the 3D view and in a section.
- `tests/sweep_edit.rs` (13 tests): Delete removing only the sweep; Modify Returns turning an end square again at 90°; an end grip dragged past the other; a click on a sweep brings Modify | Wall Sweeps; Modify Returns marks an end and a click returns it or cuts it straight, with the angle typed; Add/Remove Walls; Restart keeping the height; an end grip dragged; the ribbon's Vertical; the Wall drop-down; a selected sweep's Properties changing it; Return Options whole in the Options Bar in a short window, in both layouts, and the house moving below a long Options Bar.
- `sweep_payloads` feeds the new commands to `hostile_params_never_panic_or_break_the_model`.
- I also tried it on a copy of a real house model imported from Revit, with 44 layered stone walls. The 3D view, floor plan and section all look right, and the corners mitre.

`cargo fmt --check` passes. `cargo clippy --workspace --all-targets -- -D warnings` is clean apart from two lints in code this PR doesn't touch: `railings/path.rs:239` (`manual_range_contains`) and `render.rs:4082` (`drop_non_drop`). Both are new in Rust 1.97. `cargo test -p bimcraft-core --lib` passes (4,397 tests, the hostile-input sweep included), and so do its integration tests (`--test '*'`, `agent_docs` included). `cargo test -p bimcraft-ui-egui` passes (2,903 tests) on a machine without a graphics adapter, apart from the 7 tests that need one. Those 7 pass on an RTX 5060 Ti on Windows, along with the rest of the Family Editor tests (666 of 666, 2 screenshot-only tests ignored, run with `--test-threads=1`); that run was on e8d523d, before the last two commits, which don't touch the Family Editor. The branch has upstream's main of 18 December (5d7e081, egui 0.38) merged in.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7chymj6hWwrgiMgbg
