<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
## In short

BIMCraft can now run fascias along a roof's eaves from profile families, but nothing models the gutter in front of them. Today a gutter has to be faked with a wall sweep or left out of the model. `storm_size` can size a gutter by NBR 10844, but there is no gutter element for it to size.

This PR adds gutters as Revit has them. A gutter is a profile family's cross-section carried along a roof's level eaves. It hangs on the edge you click: the roof's edge at the underside of its build-up, the edge at its top, or any edge of a fascia's outline. A gutter is of a gutter type that holds its profile and material. It mitres with the same gutter where their origins meet, on one roof or two, and with nothing else. Gutters can be scheduled and hidden in a view as Roofs > Gutters.

The payoff is that a roof's eave can be modelled the way Revit users already do it: the fascia, then the gutter hung on it. Both follow the roof when it is edited, and a gutter goes with the fascia it hangs on when that fascia is deleted.

Draft. The fascia it builds on is now in `main` (batch 19), so the diff against `main` is the gutter alone.

## What it adds

- **Commands** `gutter`, `gutter_modify` and `gutter_remove`. Each gutter is a part of its roof (`Roof::gutters`) with its own id and GUID, named by index, id or GUID. `gutter` and `gutter_modify` return the gutter's `length`, and `elements` shows it.
- **Where it hangs**, as Revit hangs a gutter on the edge clicked:
  - `on: bottom` (the default): the roof's edge at the underside of its build-up.
  - `top`: the roof's edge at the top of its build-up.
  - `fascia` with `corner`: any corner of the placed fascia's outline, each of which is an edge along the eave. With no `corner` it takes the outermost.
  - A gutter on a fascia moves with the fascia's type, offsets, angle and flips.
- **Options:** `horizontal` and `vertical` offsets (±10 m), `angle` (-360° to 360°), `flip` and `upside_down` (Revit's Flip About Vertical and Horizontal Axis), and `mark`.
- **Gutter types** (`types.gutter`, `type {category: gutter, name, profile, profile_type, material?}`), as Revit's type holds the profile and the material. Purge, rename, Insert from File and family rename all follow them.
- **Joins:** two runs mitre only when they are the same gutter (type, host edge, offsets, angle and flips) and their origins meet at the same x, y and z. A gutter never mitres with a fascia or a wall sweep. There is no join switch, as in Revit. Mitres look only at the same gutters on roofs whose footprint touches, so the cost grows with the roofs, not with their square.
- **It follows the roof.** Edge numbers are renumbered when a command changes the footprint (`gutter::keep`, using the fascia's `remap_edges`). An eave that becomes a gable isn't built until it is an eave again.
- **It follows the fascia.** A gutter comes off each eave its fascia leaves and is deleted with the fascia when it has no eaves left, as Revit deletes a hosted gutter. `fascia_remove` says so in its reply.
- **Refused**, with a message that says what to fix:
  - the same gutter twice along one eave;
  - `on: fascia` along an eave with no fascia;
  - a corner the fascia doesn't have;
  - offsets past the cap;
  - a gutter type, profile, profile type or material the project doesn't have;
  - more than 64 gutters on a roof, or more than a family's triangles for a roof's gutters together.
- **Drawn** in 3D in the type's material and in plan, cut or seen below the cut, as a wall's sweeps.
- **Roofs > Gutters** (`roofgutter`) is a subcategory that Visibility/Graphics shows and hides, in 3D and in plan. `schedule {category: gutter}` lists a row for each gutter, with type, length, mark, roof and level.
- **The desktop:** Roof: Gutter, after Fascia in the Roof drop-down. In a 3D view, the edge nearest the cursor lights along its whole length in the pre-selection colour, with no halftone preview, as Revit lights what a click picks. That edge is a roof's eave at its underside or top, or any edge of a fascia.
  - The first click starts a gutter, and later clicks add their eaves to it until Restart Gutter (the Placement panel).
  - A click on an eave the gutter already has lights in the error colour and takes it off (Add/Remove Segments).
  - The Type Selector picks the gutter type, and Edit Type sets its Profile and Material. The Options Bar has nothing of its own, as Revit's.
- **Docs:** `docs/areas/levels-walls-roofs.md` (the gutter paragraph), ROADMAP and the module map.

Clean-room: the behaviour comes from Autodesk's public help pages and from testing in Revit 2027. No Autodesk content is copied.

Left out: downspouts (to be sized by `storm_size`), end caps, gutters on model lines and sloped edges, picking a placed gutter on its own (its Properties), and IFC.

## Screenshots

Roof: Gutter hovering a fascia's outer edge, which lights along the whole eave (BIMCraft look, light and dark):

![Gutter tool, light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/gutters/gutter-bimcraft-light.png)

![Gutter tool, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/gutters/gutter-bimcraft-dark.png)

A gutter hung on a cornice fascia, mitred at the corner:

![Gutter corner](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/gutters/gutter-corner-bimcraft-light.png)

## Tests

- Engine (`cargo test -p bimcraft-core`): 4,850 passed, 0 failed across 45 test binaries, 16 ignored, including `hostile_params_never_panic_or_break_the_model`. Run on ecbea577.
- Desktop (`cargo test -p bimcraft-ui-egui`): 2,984 passed, 15 ignored. One test fails here, `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, because the cloud machine has no real graphics card. It does not touch gutters.

On 14fa9bea: 164 engine tests and 64 desktop gutter, fascia, schedule and menu tests pass, and Rust 1.100 clippy, fmt and `cargo i18n check` are clean.

`cargo fmt --check` is clean, and `cargo +1.100 clippy --workspace --all-targets -- -D warnings` (the Rust that upstream CI runs) is clean with no lints allowed.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5Mc5HTVYs6Ege3Lyg
