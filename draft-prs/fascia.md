<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
## In short

Today BIMCraft roofs end at a bare edge. The board or moulding along the eave of a real roof, its fascia, has to be faked with a wall sweep or left out of the model.

This PR adds fascias the way Revit has them. A fascia is a profile family's cross-section (the same profiles wall sweeps use) carried along a roof's level eaves. It hangs from the eave's underside or its top. It is of a fascia type that holds the profile and the material. It mitres at corners with the same fascia when their origins meet, on one roof or two. It follows the roof when its footprint is edited. Fascias can be scheduled and hidden in a view as Roofs > Fascias.

The payoff is that a roof's eave can be modelled as a drawing set shows it, for example a cornice hung under the deck. Gutters and soffits, in the drafts that follow, build on it.

Draft. It is rebased onto today's `main` (d7535715) and stacked on nothing. The gutter and soffit drafts stack on this one.

## What it adds

- **Commands** `fascia`, `fascia_modify` and `fascia_remove`. Each fascia is a part of its roof (`Roof::fascias`) with its own id and GUID, named by index, id or GUID. `fascia` and `fascia_modify` return the fascia's `length`. `fascia {roof, type}` with no `edges` runs it along every level eave.
- **Where it hangs:** `at: bottom` (the default) is the eave's underside, and `at: top` is the top of the roof's build-up, Revit's two edges of an eave. There are `horizontal` and `vertical` offsets (±3 m), `angle` (-360° to 360°), `flip` and `upside_down` (Revit's Flip About Vertical and Horizontal Axis), and `mark`.
- **Fascia types** (`types.fascia`, `type {category: fascia, name, profile, profile_type, material?}`), as Revit's type holds the profile and the material. Purge, rename, Insert from File and a profile family's rename all follow them.
- **Joins:** two runs mitre only when they are the same fascia (type, `at`, offsets, angle and flips) and their origins meet at the same x, y and z, as tested in Revit 2027. There is no join switch, as in Revit. Anything else is cut square. A fascia never mitres with a wall sweep. Mitres look only at roofs whose footprint touches, so building every roof grows with the roofs, not with their square.
- **It follows the roof.** When a command changes a roof's footprint, `fascia::keep` numbers the fascias' edges again (`fascia::remap_edges`):
  - an edge cut in two carries the fascia on both halves;
  - an edge that is gone drops out;
  - a fascia left on no edge is deleted.
  - An eave that becomes a gable isn't built until it is an eave again.
- **Refused**, with a message that says what to fix:
  - the same fascia twice along one eave;
  - offsets past the cap;
  - an edge named twice;
  - a fascia type, profile, profile type or material the project doesn't have;
  - more than 64 fascias on a roof, or too many triangles for one roof's fascias together.
- **Drawn** in 3D in the type's material and in plan, cut or seen below the cut, as a wall's sweeps.
- **Roofs > Fascias** (`rooffascia`) is a subcategory that Visibility/Graphics shows and hides, in 3D and in plan. `schedule {category: fascia}` lists a row for each fascia, with type, length, mark, roof and level.
- **The desktop:**
  - **Roof drop-down**, in Revit's order: Roof by Footprint, Roof by Extrusion and Roof by Face, a rule, then Roof: Fascia. Its rows show the tools' large icons, and Wall's drop-down does too. Roof by Face gets an icon of its own.
  - **Placing**, in a 3D view: the eave edge nearest the cursor, its underside or its top, lights along its whole length in the pre-selection colour, with no halftone preview, as Revit lights what a click picks. The first click starts a fascia, and later clicks add their eaves to it until Restart Fascia. A click on an eave that the fascia already has lights in the error colour and takes it off. The Type Selector picks the fascia type, Edit Type sets its Profile and Material, and the Options Bar has nothing of its own.
  - **Modify | Fascias:** a click on a placed fascia selects it, not its roof. Its Properties show:
    - its type, with Edit Type;
    - Vertical and Horizontal Profile Offset;
    - Angle and Mark;
    - Length, read only.

    Delete removes the fascia alone. The Profile panel has Add/Remove Segments, Flip About Horizontal Axis and Flip About Vertical Axis.
- **Docs:** the fascia paragraph in `docs/areas/levels-walls-roofs.md`, the ROADMAP row and the module map.

The file format is unchanged: FORMAT 22, unreleased, gains the optional `fascias` on a roof and `types.fascia`.

Clean-room: the behaviour comes from Autodesk's public help pages (Add Fascia, Fascia Instance Properties, Add/Remove Segments, Flip, Modify Mitering) and from testing in Revit 2027. No Autodesk content is copied, and the icons are drawn here.

Left out:
- rake fascias and their cornice returns;
- end cuts (Vertical, Horizontal and Perpendicular, Revit's Modify Mitering);
- fascias on roofs by extrusion and on shaped roofs, and segments on another roof than the fascia's;
- Revit's on-canvas flip arrows (the flips are ribbon buttons);
- a picked fascia lights its whole roof rather than itself;
- IFC (in its own draft).

## Screenshots

Roof: Fascia in the Roof drop-down, as Revit lists it (Revit-style look, dark):

![Roof drop-down](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/fascia/fascia-finding-it-rev-dark.png)

Placing: the eave under the cursor lit along its whole length, two eaves done (BIMCraft look, light):

![Placing a fascia](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/fascia/fascia-bimcraft-light.png)

A cornice fascia mitred at the corner, hung under the deck:

![Fascia corner](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/fascia/fascia-corner-rev-light.png)

Modify | Fascias with a fascia picked, and its Properties:

![Modify Fascias](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/fascia/fascia-selected-rev-light.png)

## Tests

Run on the branch (15 commits on main d7535715, tip af81c5c2):

- `cargo fmt --check`: clean.
- `cargo test -p bimcraft-core`: 4,503 passed (the library, without the long `hostile_params_never_panic_or_break_the_model` sweep, which didn't finish in our cloud box's time limit), plus `tests/agent_docs` 3 passed.
- `cargo test -p bimcraft-ui-egui`: 2,975 passed, 14 ignored; 7 failed with "No adapter found" because our box has no GPU (they pass on a machine with one).
- `cargo clippy --workspace --all-targets -- -D warnings`: clean apart from two lints already on main under Rust 1.97 (`manual_range_contains` in `railings/path.rs`, `drop_non_drop` in `render.rs`), which this PR doesn't touch.

The branch also carries one desktop commit from our UI work (65ebd70a): Roof is one ribbon button with its kinds under it, Roof by Face is in the palette, and a picked fascia lights alone.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7qmYLsCy1T6D5XKvz
