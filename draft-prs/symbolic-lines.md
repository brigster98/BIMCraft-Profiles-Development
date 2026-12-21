<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today every line in a profile is part of its solid outline, so anything drawn in it gets extruded along the wall. There's no way to show detail such as the blocking behind a cornice without it becoming part of the trim.

This PR adds symbolic profile lines: lines drawn in a profile that never become solid. They appear only where a section cuts a wall sweep square, as the detail of that cut. A CAD drawing can also be brought into a profile, choosing for each layer whether it becomes outline, symbolic lines, or is skipped.

So a cornice can be drawn once with its blocking, and every section through its sweeps shows that detail, while the 3D model stays clean. And a new profile now starts from New Family > Profiles, blank or from a template that says where the host, wall, mullion, rail or stair tread is.

Draft, stacked on #933 (profile constraints): the diff here includes its commits until it merges. Review after #933.

It overlaps #856 (Family Editor lines and regions), which changes how a family's symbols are stored and drawn; a profile's symbolic lines are those symbols. This branch adapts to #856 if it lands first: say which order you prefer.

It adds what a maintainer suggested: a profile line that is drawn but never extruded. A profile's symbolic lines show where a section cuts a wall sweep square to its run, which is what a cornice's blocking or a mullion's detail needs. A CAD drawing can be brought into a family exploded, either as the profile's outline or as symbolic lines. New Family also gets Profiles, with templates after Revit's.

## Symbolic lines (`family/profile.rs`, `walls/sweeps.rs`, `render.rs`)

- A profile family's `symbols` are now its symbolic lines. They are lines and arcs, given as numbers or formulas over its parameters, and `profile_regions` never reads them, so they build nothing. `check_profiles` no longer refuses symbols on a profile.
- Symbolic lines go with the outline as its locks size it (`Family::symbols_following`, run by `flexed`). A point drawn as numbers on a corner of the outline stays on that corner, and one on a reference plane of the family's own that moved goes with the plane (with each, where two moved planes cross). A point drawn by a formula is the formula's. The editor and sections both draw them so.
- `walls::sweeps::symbolic` places a sweep's profile symbolic lines in a section's axes. This happens only when the section's line cuts the sweep square to its run, within its length, and not where a door or a window stops it. They are placed as the outline is, with its offset, flip and the sweep's type. A cut that isn't square, a plan, the 3D view and a vertical sweep draw none, as in Revit.
- `render::section_base` draws them over the cut in the projection pen, owned by the wall.

## Import CAD into a family (`commands.rs`)

`import_cad` with `family` explodes a DXF into a family:

- `as: profile` adds its lines, arcs (kept as arcs) and circles to a profile family's outline, which builds. Polylines and splines come in as runs of lines. Points closer than a profile's shortest line are merged, so a spline's many tiny segments still make a valid outline.
- `as: symbolic` adds its lines to the family's symbols.
- `layers` picks the layers to bring in. `at` and `angle` place the drawing's origin. `units` or `scale` read it the way a plan's import does. Points and texts are left out and counted.
- It goes through `family`, so every line gets its id and GUID and the whole family is checked. A drawing whose lines can't make an outline is refused, and nothing changes.

## Convert Lines and a drawing's layers (`commands.rs`, `family/profile.rs`)

- `convert_lines` is Revit's Convert Lines. Each GUID given, of a profile line or a symbolic line or arc, becomes the other kind. Numbers and formulas are kept, and an arc's numbers are worked out for the family's first type (or `type`). Dimensions and locks on a line made symbolic go, because symbolic lines keep none. An outline that no longer closes is refused in plain words ("converting this line would leave its outline open: … convert every line of a loop together"), and nothing changes.
- `dxf_layers {path}` reads a drawing's layers (each one's entities, how many are lines, and whether its file shows it) and brings nothing in. Import CAD's dialog lists them.

## The Family Editor, laid out as Revit's Profile template

- **Create tab:** Revit's order: Detail (Line, with a Subcategory drop-down beside it; Detail Component and Detail Group greyed), Dimension (Aligned, Angular, Radial, Diameter), Text, Datum and Work Plane. Choosing Profiles makes Line open the outline's sketch (a new one when the profile has none). Choosing Symbolic Profile Lines makes Line draw a symbolic line in the plan. Text is a note in the profile's plan, which a sweep's section doesn't draw. There is no Forms, Model or Connectors panel.
- **Picking lines:** a click on the outline picks the one line under it (`Family::profile_line_at`), before a centre plane lying under it, and only the lines picked show their arrows. Ctrl adds lines and Shift takes them away. A click on a symbolic line picks it. The lines picked are highlighted alone.
- **Modify | Lines:** shows for any profile lines selected. Its Subcategory drop-down (blank for a mix; choosing one converts the lines of the other kind) and Edit > Convert Lines (every line selected) run `convert_lines` on the draft. Edit Lines opens the outline's sketch, titled Modify | Place Lines. Visibility Settings is there for the outline.
- **Nothing of the twin shows.** The editor keeps a profile's outline as one extrusion inside, but the user never sees it: no Extrusion Start or End, Depth, Work Plane, Material, Solid/Void, Cut, Join or Paint. Properties reads Lines (n) and their Subcategory. The family's own Properties keep Shared and OmniClass, and leave out Work Plane-Based, Always Vertical, Cut with Voids When Loaded, a room point, Cut in Views and Default Elevation. The browser lists Profile Lines and Symbolic Profile Lines.
- **Framing:** a profile's views are framed on its lines, its own planes and its origin, with a quarter of their size round them, so a 3/4" board fills the view instead of opening as a speck in a two metre room (`views::profile_room`).
- **Insert > Import CAD:** opens a dialog (`editor/cad_dialog.rs`) that lists the drawing's layers. Each layer is set to Profile Lines, Symbolic Lines or Don't Import, and the dialog also sets the units. A layer with lines starts as Symbolic Lines, so an import lands on Symbolic Profile Lines unless told otherwise. OK runs `import_cad` for each kind, origin to origin, as one step of the document's history. A family that isn't a profile offers Symbolic Lines and Don't Import.

Screenshots in the light and dark looks (Create tab, the outline selected, one line picked, Import CAD) come from the ignored `profile_lines_shots` test:

![Create tab, light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/profile-create-light.png)
![Create tab, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/profile-create-dark.png)
![Modify | Lines](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/profile-modify-lines-light.png)
![One line picked](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/profile-one-line-light.png)
![Import CAD, light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/profile-import-cad-light.png)
![Import CAD, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/profile-import-cad-dark.png)

## Profile templates (`family/profile.rs`, `editor.rs`, `start.rs`)

- `family` takes `template`: Profile, Profile - Hosted, Profile - Mullion, Profile - Rail, Profile - Reveal or Profile - Stair Nosing (`PROFILE_TEMPLATES`). It makes a new profile family with one type, Standard, unless `types` gives others, and no outline. Each template's notes stand beside the centre planes, which cross at the origin a sweep places: Host Face and Host (the host on the left), Wall Face and Wall (the wall on the right), Center of Mullion with Interior and Exterior and where panels stop, Rail Centerline and Rail Top, Tread Surface and Riser Face with the quadrant the nosing is drawn in. The wording is our own. The notes are text, which a sweep's section never draws. It refuses a family that already exists, another category, `symbols` given with it, and a family loaded from a file.
- New Family lists Profiles. Picked, its templates follow under it, indented, Profile (blank) first. The start page's New Family gives them as a submenu. The browser heads a template's notes Text.
- Revit's Profile Usage, which each of its templates sets, has no field here.

![New Family with Profiles picked](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/new-family-profiles-rev-light.png)
![Profile - Hosted](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/profile-template-hosted-rev-light.png)
![Profile - Mullion](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/profile-template-mullion-rev-light.png)
![Profile - Stair Nosing](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/profile-template-stair-nosing-rev-light.png)
![New Family, BIMCraft layout, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/new-family-profiles-bimcraft-dark.png)
![Profile - Reveal, BIMCraft layout, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-symbolic/profile-template-reveal-bimcraft-dark.png)

## Tests

- `wall_sweep_tests.rs`: a band's diagonal drawn as a symbolic line. It builds nothing, and a section across the sweep draws it, sized by each type and mirrored when flipped. It's absent along the sweep and past its end, and the file keeps it.
- `profile_cad_tests.rs`: a board drawn in inches. Its detail layer is exploded into the outline with the arc kept, its blocking layer comes in as symbolic lines that a section draws, and a note is left out. Refusals cover a family that isn't a profile, a bad `as`, plan-only keys, a missing family, an empty layer, an outline that crosses itself (with nothing changed), and hostile numbers.
- `profile_cad_tests.rs` also builds and sweeps a 1" x 2" board with 1/16" and 1/4" eased corners and a 1/16" hole. Small arcs and circles are now cut into chords no shorter than 1.5 mm (`sketch::chorded`), where before their chords came closer than the sketch's 1 mm tolerance and the profile was refused.
- `profile_cad_tests.rs` also covers `convert_lines`: a board's outline made symbolic and back with its formulas kept, an arc kept an arc both ways, and refusals for an outline that wouldn't close, a text, another family's line, a family that isn't a profile and hostile input. `dxf_layers` lists a drawing's layers and changes nothing.
- `family_profile_constraints_tests.rs`: a locked board's symbolic lines follow a corner and the Top plane into the 1x8, a point off them stays, and a formula stays a formula.
- `tests/profile_align.rs`: one outline line picked by a click, Convert Lines on it refused in plain words, Ctrl and Shift adding and taking lines away, a symbolic line picked by a click; none of the extrusion's parts on screen and Edit Lines opening Modify | Place Lines; a small profile opening fitted; the profile's Create tab (Line and its Subcategory, the dimension kinds and Text, with no Forms), Line drawing an outline and then a symbolic line by clicks, Modify | Lines converting the outline and refusing a lone line back, Import CAD's dialog bringing one layer in as the outline and another as symbolic lines, and every result loaded into the project.
- `profile_template_tests.rs`: each template's notes, the host left of Hosted's face and the wall right of Reveal's, the nosing's note in its quadrant, refusals, a profile drawn from a template sweeping with its notes kept out of the section, and the editor's starter matching the command. `tests/family_open.rs`: New Family's Profiles and its templates, and the start page's submenu. `profile_template_shots` (ignored) takes them in both layouts, light and dark.
- Ignored tests use a real cornice drawn in a CAD program: a 2x frieze, a bed mould and a fascia moulding with splines and arcs. The drawing is a user's, so it is read from `BIMCRAFT_CORNICE_DXF` and not kept in the repository. It explodes into a profile that builds, keeps the void behind the bed mould as a hole, and a wall sweep of it builds. A section picture shows the frieze's blocking crossed by two symbolic lines.

## Format

A profile family's `symbols` use the existing `symbols` field. A profile family is a FORMAT 22 addition, so this needs no new step while FORMAT 22 is unreleased.

## Not in this PR

- A CAD drawing kept whole in a profile (one insert, not exploded), and detail item families nested in profiles. Detail items are their own category, worked out separately (`detail_item`). Both will place through one `ProfileInsert`.
- Symbolic lines following corners that a formula sizes rather than a lock: a point typed as numbers stays at the size it was typed when the outline's own lines use formulas like `"Width"`.
- Symbolic lines aligned and locked themselves (they follow corners and planes, as above), and their own Visibility/Graphics subcategory.
- Arc Length dimensions.
- Placing the drawing anywhere but origin to origin from the dialog. The command takes `at` and `angle`.
- Symbolic lines in plans of vertical sweeps.
- Symbolic lines on curved walls' sweeps (#956): a section draws them only on straight walls for now.

## Checks

Run on this branch's tip, with upstream main of 2026-12-21 (7e7ccf1f, with #948 Model by Code and #956 curved sweeps) merged in:

- `cargo fmt --check` passes.
- `cargo clippy --workspace --all-targets -- -D warnings` is clean on Rust 1.100, as CI runs it.
- `cargo i18n check` passes.
- The core's 4,569 library tests pass (18 ignored), and its integration tests pass.
- The desktop's 3,001 tests pass. One more, `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, fails on the cloud machine's software Vulkan driver (lavapipe). It's an upstream test of section box caps that this PR doesn't touch.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF95u8UngoTnvg72wL3
