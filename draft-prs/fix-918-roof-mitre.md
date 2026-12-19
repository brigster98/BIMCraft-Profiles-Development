<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A roof's faces can have different pitches, and each face is the roof type's thickness measured square to its own slope, so a steeper face is thicker measured straight up. Today BimCraft cuts every face straight down along the line where the undersides meet. At a ridge or a hip the steeper face's top then sticks up above its neighbour (the 14 mm spike in #918), and in a valley it leaves a notch.

This PR works out where the faces' *tops* meet, the same way BimCraft already works out where their undersides meet, and trims each face to that. Faces of different pitches now meet in a clean mitre at ridges, hips and valleys. Roofs whose faces all share one pitch come out exactly as before.

Fixes #918. Thanks to @davedacrack for the report and for the observation that Revit mitres these joins.

## The cause

`Model::roof_prisms` gave each face of the straight skeleton a prism with plumb sides, from its underside plane up its plumb rise (thickness / cos slope). With different slopes the plumb rises differ, so the tops don't meet over the underside skeleton's lines.

## What it changes

- `Model::roof_tops` (new, crate-only): the roof's top as a straight skeleton of its own. Each face's top plane reaches the eave height at its edge moved out by rise / tan, so the tops are a level-eave roof of the same slopes and speeds over the moved footprint, and the weighted skeleton gives where they meet exactly. It returns `None`, and the roof keeps today's plumb cut, for a roof of one slope, a shaped, extruded or flat roof, a moved footprint that folds over itself (a thick roof past a short edge beside a reflex corner, or a small courtyard), or any skeleton failure.
- `Model::roof_prisms` cuts each underside piece by those top pieces: each cell runs from its own underside up to the top plane over it, so the union is the mitred solid.
- `view3d::slab_solids` draws such roofs as prisms (the slab path assumes a top parallel to the underside), and `framed_roof` bands a mitred prism between its two planes. Each works out the top once.
- `roof_quantities` keeps the area from the underside's pitch, so schedules don't move; the volume is now the mitred one.
- `roof_footprint_skeleton` is pulled out of `roof_faces_indexed` unchanged, so both skeletons read the same rings, slopes and speeds.
- A paragraph in `docs/areas/levels-walls-roofs.md`.

## Not in this PR (follow-ups)

- IFC export (`roof_slabs`) still writes each piece as an extruded slab with the plumb rise, so the IFC solid differs from the 3D view by the sliver along the joint. An extruded `IfcSlab` can't hold a top that isn't parallel to its base; I'd split each piece into the same prisms and write each as an extrusion with a clipping half-space (`IfcBooleanClippingResult`), which keeps it a swept solid.
- Wood framing (`framing/roof.rs`) still sizes rafters from the plumb rise; the difference is the few millimetres of the sliver.

## Before and after

Section across the hip end (top: before, the step at the hip; bottom: after):

![Section across the hip end, before (top) and after (bottom)](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/c1d627c48da784912e2c7375bb5327f0c8dfe818/issue-918/hip-section-before-after.png)

## Tests

In `roof_slopes_tests.rs`, written first and seen failing:

- The issue's roof (sides 52.4°, hip end 55°, a gable): the top is the lowest top plane everywhere (30.9 mm off before), with no step across the ridge, the hip or where they meet, and the volume a hair under the plumb one.
- An L with a 50° wing against 30°: no step across the valley (a 120 mm step before).
- A thick roof over a narrow notch, whose moved footprint folds over itself: it falls back to the plumb cut, covers its footprint and holds the plumb volume.
- A roof of one slope keeps one prism per face, its top parallel.

`cargo test -p bimcraft-core` at cd849a32: 4,488 passed, 16 ignored, 0 failed (and every integration test). At 014a0b91 the whole workspace passed apart from 7 egui_kittest GPU tests that need a graphics adapter the build machine lacks. `cargo fmt --check` passes. `cargo clippy --workspace --all-targets -- -D warnings` passes on Rust 1.100.1.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8nJCymrBSSYWc48Z1
