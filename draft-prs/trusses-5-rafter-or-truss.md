<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #970** (plate offsets), which depends on #969, #968 and #967, **and on #959** (Pick Walls floors), which depends on #955. Please take those first. The diff here includes their commits until they land.

## In short

A roof sits on its walls. A Rafter or Truss setting can say where the roof's base height is measured on the wall it bears on. With Truss it's the wall's outside face, and with Rafter it's the inside face. That is the finish face, or the core's face with "Extend into wall (to core)". In BimCraft a roof's height is measured only at its eave, so a roof can't sit on a wall the way it's framed.

This PR lets a roof's sketch lines be picked on walls, as #959 does for floors, and adds `rafter_or_truss`. On a picked edge the underside meets the roof's plate height at the wall's inside face (rafter) or outside face (truss). A picked roof also follows its walls. When a wall moves or gets a thicker type, its eave moves with it, the overhang stays the same distance out from the face, and each edge keeps its slope, plate offset and gable.

The payoff: the roof sits on the walls the way it's framed, and stays there through edits. Fascias, gutters and framing then read each eave where it really is.

The last of three roof improvements, after #969 and #970.

## What it adds

- `Roof.rafter_or_truss`: `rafter` or `truss`. Left out, the roof bears at the eave as before.
- A roof's sketch lines take `picked` (`{wall, face, offset}`; the offset is the line's overhang out from the face). The roof command's `overhang` over picked lines goes into their offsets.
- `Model::roof_bearings(r)` and `roof_bearing(r, edge)` give how far in from the eave the bearing face lies, found once per footprint. They return None for a line drawn by hand or a curved or skewed face. `edge_plate` brings the eave down by that run at its slope, so the moved-edge skeleton of the plate offsets PR builds it.
- Bearings that can't be built (two eaves in one line at different heights, or a fold) never refuse an edit the user made to a wall. The roof is built at the datum instead, and `elements` gives `bearing_note` with each edge's `bearings`.
- `pick_walls::follow` takes roofs: a moved, flipped or retyped wall moves its eave. A deleted wall leaves its edge drawn, with a warning. A roof pasted without its walls lets them go, and one pasted with them follows the copies. The Copy tool does the same: a roof copied with its walls follows the copies, and one copied alone follows none.
- An `overhang` given over a sketch with picked lines moves every line out from the roof, whichever face a line was picked on, the straight lines drawn between them too.
- Desktop: a roof finished with Pick Walls lines keeps its picks, so it follows its walls, and Edit Boundary opens with them. Properties has Rafter or Truss (None, Rafter, Truss).
- After this lands, anything keyed on a roof's edge numbers (fascias #941, gutters #945, soffit locks #957) must treat a followed roof as redrawn. Whichever PR lands second carries that change, with a test.

Format 22 note added. No bump.

## Tests

`roof_bearing_tests.rs`: truss and rafter heights at the faces, core faces with an overhang, plate offsets on top, a hand-drawn roof, a truss on one slope's finish faces giving the roof as before, bearings left out without refusing a wall's type change, and serde and refusals. `roof_follow_tests.rs`: a moved wall (the plate offset stays, and the bearing still reads), a thicker type, a gable on a moved wall, a deleted wall, an overhang over picked lines, and a roof pasted with and without its walls. On 7c0ff054 the core passes 4,554 library tests and 321 integration tests in 43 binaries, with none failing. The desktop passes 2,973; the 7 that fail need a graphics card, and fail the same way on main. On the latest commit, with the whole stack in it, the roof, framing, tag and fascia tests pass: 494 in the core and 305 in the desktop. The full suites were not run again there.

## Pictures

![Rafter or Truss](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/roofs/rafter-or-truss.png)

The same walls and roof: Truss puts the underside at the plate height on the wall's outside face, Rafter on its inside face.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8zfbu1qapduRA8Wed
