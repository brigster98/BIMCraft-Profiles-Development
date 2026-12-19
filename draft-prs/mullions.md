<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
## In short

Today every curtain wall mullion in BimCraft is a plain rectangle: a width and a depth. Real storefront and curtain wall mullions are extrusions with steps, caps and glazing pockets, and in Revit you get that shape by picking a Profile family on the mullion type.

This PR adds that. A mullion type can name a profile family and type in place of its width and depth. The mullion then shows that outline in 3D, in a plan or section that cuts it, and in IFC. The glass stops where the outline crosses the profile's centre line, just as Revit trims panels.

The payoff: curtain walls that read like real systems in plans, sections and exports, with no change to rectangular mullions or existing files.

Draft. It stands on upstream main alone and stacks on no other PR. The Profile - Mullion family template that goes with it is in the symbolic profile lines branch, which opens after #933. This PR works with any profile family.

## What it adds

- `type {category: mullion, name, profile: {family, type}}` takes the place of `width` and `depth`. Giving both is refused. `profile: null` with a width and depth turns the type back into a rectangle.
- **Orientation, as Revit places it.** The profile is drawn as Revit's Profile-Mullion template has it: interior above y = 0 (the Center (Front/Back) plane), exterior below, origin on the Center of Mullion. Revit mirrors that drawing across the plane into the wall, and BimCraft now does the same. The profile's exterior lands on the wall's exterior, and its x runs along the wall's direction. On horizontals, the profile's x runs up the face. Both were checked in Revit 2027 with an asymmetric L profile, in a plan and in a section through the horizontals.
- `MullionType::section` works out the box round the outline, the outline itself, and the panel stop where the outline crosses y = 0. Layout, picking, schedules and bounds use the box, as a rectangle's would.
- **3D:** verticals and horizontals are the outline extruded along their length (`Shape::profile`), holes included. The 3D view pulls glass back 0.1 mm from a profiled mullion (`view3d::GLASS_PULL`) so the panel's end face doesn't z-fight the stem. The model, schedules and IFC keep the panel's real size.
- **Panels** stop where the outline crosses its centre plane, on each side separately, so an asymmetric profile trims its two panels differently.
- **Joins butt.** A mullion ending at a crossing butts against the other mullion's box, not its outline. A narrow stem therefore leaves a gap in plan. Revit does the same: its users report that the widest part of the profile is read as the reference ([Autodesk forum](https://forums.autodesk.com/t5/revit-architecture-forum/mullions-not-intersecting-issue/m-p/12141745)).
- **Plan and section** cuts fill the outline in the mullion's cut pen and poche.
- **IFC** writes an `IfcMember` of `IfcExtrudedAreaSolid`s from the outline, in IFC4 and IFC2x3.
- **References:** a mullion type holds its profile family and type by GUID (`Model::lib_refs_mut`). Renames follow into the type, Purge keeps a profile in use, and deleting a profile family or type a mullion type names is refused.
- **Desktop:** Type Properties has a Profile drop-down ("Default (Rectangular)" plus every profile family type). Width and Depth grey out to the profile's box.
- **Angle** (`rotation`, -90 to 90 as Revit's help gives it) turns any plain mullion's section about its grid line, rectangles included, as Revit does. A turned rectangle is its outline swept, so it stops panels the way a profile does. Corner mullions keep their own rotation.
- **Position** (`position`), as Revit's: `perpendicular_to_face` is the usual. `parallel_to_ground` turns a horizontal mullion's section back by the slope on a sloped face (a slanted curtain wall, Revit's sloped glazing), so it stands as it would on an upright wall; Angle turns it on from there ([Autodesk help](https://help.autodesk.com/cloudhelp/2026/ENU/Revit-ArchDesign/files/GUID-DC48E9A8-C040-453B-A2F0-0BBE719F9614.htm)). Corner mullions have no Position.
- **Type Properties** shows Angle under Constraints and Position under Construction, below Profile.
- FORMAT stays 22: it's unreleased, and v1.0.0-pre.1 is 21.

Left out for now:
- profiled mullions don't mitre;
- shaped (region) walls cut a profiled mullion as its box;
- Revit's Profile Usage isn't supported;
- seen below a plan's cut, a horizontal draws as its box, without the lines Revit adds where the profile steps;
- symbolic lines and detail items nested in the profile are a later PR.

## Screenshots

Rendered by the app without a graphics card.

A curtain wall with profiled mullions in 3D:

![Profiled mullions in 3D](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/mullions/mullions-3d-exterior.png)

The plan cut, and a section through the horizontals:

![Plan](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/mullions/mullions-plan.png)

![Section detail](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/mullions/mullions-section-detail.png)

The mullion type's Type Properties, Revit-style layout light and BIMCraft layout dark:

![Type Properties, light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/mullions/type-properties-rev-light.png)

![Type Properties, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/mullions/type-properties-bimcraft-dark.png)

## Tests

New tests are in `crates/core/src/curtain_profile_tests.rs` and `crates/ui-egui/src/tests/curtain.rs`. They cover:
- the section box and panel stops;
- verticals and horizontals: placement, closed volumes, and the profile's x up the face;
- butts where boxes would mitre;
- Angle;
- rename, purge and delete refusals;
- a file round trip;
- hostile payloads;
- the plan cut's area;
- IFC4 and IFC2x3 solids;
- the 3D glass pull-back;
- Angle on rectangles, and Parallel to Ground standing a horizontal level on faces leaning 30° and -20°;
- the Type Properties Profile, Angle and Position rows.

- `cargo test -p bimcraft-core --lib --tests`: 4,821 passed, 0 failed (16 ignored) two commits before the tip (before the mirror and Angle/Position commits).
- Core curtain tests at the tip, with the hostile-input sweep over every command (`--lib -- curtain hostile_params`): 210 passed, 0 failed.
- Desktop curtain and mullion tests (`-p bimcraft-ui-egui --lib -- curtain mullion`): 60 passed.
- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings` is clean on this diff. Clippy 1.97 flags two lints in code this PR doesn't touch (`railings/path.rs:239` manual_range_contains, `render.rs:4222` drop_non_drop); they're upstream's and left alone.
- `cargo i18n check`: clean.
- IFC4 and IFC4.3 read with IfcOpenShell show 0 issues. IFC2x3 reports a shared `IfcProductDefinitionShape` across members. That predates this PR and happens with rectangular mullions too.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Z6FAi3jbWWtaUdaB
