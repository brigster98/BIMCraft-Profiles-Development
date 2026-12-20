<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today a BIMCraft dimension can measure a wall only to its two finish faces, its centre line and its ends. A framed wall is laid out from the face of its studs, which sits inside the wall behind the sheathing and siding, so in BIMCraft there is no way to dimension a plan the way framers read it.

This PR lets a dimension measure to a wall's core faces, the core's centre line, and any line between its layers, in plans and in sections. The Dimension tool gets Revit's **Prefer** choice on the Options Bar (Wall centerlines, Wall faces, Center of core, Faces of core), so a click anywhere over a wall takes the line you work to, and Tab steps to the others.

The payoff: plans dimensioned to the face of stud or the face of block, as US and many other drawing sets are, and the same references in sections.

Closes #579. Based on main at `d7535715`; it touches no open PR.

## What it adds

- **References** (`model::Face`, file format 22, no bump, since 22 hasn't been released):
  - `core-left` and `core-right` are the core's faces (Revit's Faces of core). `core-centre` (alias `core-center`) is the line half way through the core (Center of core).
  - `{"layer": GUID}` is the boundary on the exterior side of a layer, named by the layer's GUID in the wall's type: the exterior face of the studs, say. `{"layer-inside": GUID}` is its interior side, which is what a flipped wall's `layer` becomes, just as `left` becomes `right`.
  - The core is the span of the type's structure layers (`walls::core_faces`). A wall with no structure layer falls back to its finish faces and centre line, the same fallback Pick Walls' core uses.
- `walls::reference_offset` places every line along a wall. `walls::layer_references` lists the core's and layers' lines that lie apart from the centre line and finish faces, each once, with the core's first. So a point on the studs' face finds the core face. `Model::reference_lines` and a section's `drawing_plane::references` offer them after the wall's own lines.
- Changing a wall to a type that lacks a layer a dimension measures to goes through, as in Revit. The dimension loses that reference (its locks and segment texts follow the pairs left), or is deleted when fewer than two references remain, and the reply's `warning` says which (`dims::drop_lost_layers`, after each command, in the same undo step). Core faces and the core centre survive any type change. A type's layers keep their GUIDs when the type is given again (`commands::keep_layers`). Edit Type now sends each row's GUID, so a layer moved up or down takes its dimensions along. A script that sends no GUIDs gets them by place when the count is unchanged, and otherwise from matching layers at each end, so inserting or removing a layer never moves a dimension onto a different layer. This covers every layered type: wall, floor, roof, ceiling and toposolid.
- Known difference from Revit that was there before this branch: BIMCraft's core is the type's structure layers, as upstream's location lines already define it, where Revit's is whatever lies between its Core Boundary lines, which may include a substrate.
- **Dimension tool** (desktop):
  - "Prefer:" is a drop-down at the start of the Options Bar, with Revit's four choices in Revit's order. Wall centerlines is the default, as in Revit.
  - Over a wall, a click takes the nearest line Prefer names (`dims::preferred`). A line counts as right under the pointer only within 1.5 px, so the existing behaviour of clicking right on a face is kept. With the default (Wall centerlines, Revit's default), a click *near* a face but not on it now takes the centre line, where it used to take the face, so an existing habit picks differently.
  - Tab starts from that line and reaches every line across the wall, its core's and layers' included.
  - The line a click would take is lit before the click (in the hover colour, with the element left untinted). A line Tab reached is lit in the accent, as before.
- **Floors (#680):** no change needed. Pick Walls already has Revit's **Extend into wall (to core)**, which is on for floors. Walls' Outline also offers the centre line. Revit's Pick Walls has no centre-line choice, so we didn't add one.
- Docs: `docs/areas/views-and-graphics.md` (Dimensions).

## How Revit does it (clean-room, from Autodesk's public help)

- [Add an Aligned Dimension](https://help.autodesk.com/cloudhelp/2026/ENU/Revit-DocumentPresent/files/GUID-E0FB313E-CE57-4741-9EF5-6747BBA3BDDB.htm): the reference preference (wall centerlines, wall faces, center of core, faces of core), and Tab to cycle the references under the cursor.
- [Dimension to a Core Layer in Compound Structures](https://help.autodesk.com/cloudhelp/2023/ENU/Revit-DocumentPresent/files/GUID-2213014D-9F19-41DC-8844-937A18B45234.htm): Faces of core picks the core's boundary.
- [Create a Floor](https://help.autodesk.com/cloudhelp/2024/ENU/RevitLT-ArchDes/files/GUID-A688CED0-E08C-4ED3-A8E8-14CBE78902BB.htm): Pick Walls with Extend into wall (to core).
- Revit 2027's Options Bar, checked by a Revit user: "Prefer:" with those four entries, and Tab still reaches the other lines.

## Tests

- Core (all passing): `dimension_tests` (core faces, core centre and layers measured and followed when a wall moves; a flipped wall's references; the lines offered once each, in order; a layer the wall lacks refused; a type change dropping a layer's references with a warning, in one undo step) plus `section_dimension_tests` (core and layers in a section, offered to pick) and `dims::prefer_tests`.
- Desktop (all passing): `a_dimension_picked_over_a_wall_measures_to_the_line_prefer_names` and `tab_over_a_wall_steps_through_its_core_and_layer_lines`. The existing dimension tests still pass, 103 of them in the desktop crate.
- `prefer_screenshots` (with `BIMCRAFT_PREFER_DUMP=dir`) renders both profiles in Light, Dark, and Dark UI with a Light Canvas.
- `cargo fmt --check`, `cargo i18n check` and `cargo clippy --workspace --all-targets -- -D warnings` on Rust 1.100.1 (also `-p bimcraft-core --no-default-features`) pass. Full workspace run (`cargo test --workspace`): 8,517 pass and 1 fails. That's the full run at d5228a60's layer fix, then the core's library, layer, type, wall and hostile-parameter tests again after that commit's last change (757 pass). The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, on a software GPU (Mesa lavapipe). It fails the same way on main d7535715 on that machine, and this PR doesn't touch the GPU or section-box code.

## Screenshots

![Prefer on the Options Bar, Revit-style look, light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/7ba5a1b455978b8e78a91bbe01e79cabc7aa63e1/stud-face-dimensions/prefer-rev-light-list.png)

![Faces of core hovered, Revit-style look, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/7ba5a1b455978b8e78a91bbe01e79cabc7aa63e1/stud-face-dimensions/prefer-rev-dark-hover.png)

![BIMCraft look, dark with a light canvas](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/7ba5a1b455978b8e78a91bbe01e79cabc7aa63e1/stud-face-dimensions/prefer-bimcraft-dark-light-canvas-hover.png)

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7V1cjYXLf2zamTkyB
