<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #968** (species, grade and headers), which depends on #967. Please take those first. The diff here includes their commits until they land. #970 and #971 build on this one.

## In short

Where a sloped roof ends at the eave, the end of its rafters can be cut in different ways: Plumb (straight up and down, the default), Two Cut - Plumb and Two Cut - Square, with a Fascia Depth for the two cuts. BimCraft only builds plumb eaves.

This PR adds Rafter Cut and Fascia Depth to roofs by footprint. Two Cut - Plumb gives a plumb face as tall as the Fascia Depth, then cuts level back to the underside. Two Cut - Square gives a face square to the slope, then cuts level from its foot. A depth past the roof's thickness is kept as typed and built as the whole thickness. A depth of 0 is a knife edge.

The payoff: eaves are drawn the way the house is built, in 3D, plans and sections. Fascias and gutters can then hang where the roof really ends.

The first of three roof improvements, with #970 and #971. The desktop's Properties rows for these settings come in the next PR of the stack.

## What it adds

- `Roof.rafter_cut`: `plumb` (the default), `two_cut_plumb` or `two_cut_square`. `Roof.fascia_depth` is in mm, from 0 to `MAX_COORD`. The roof command takes both. Both are left out of a file while at their defaults.
- `Model::roof_eave_cuts` gives each face's cut planes. `roof_prisms` is the roof as built, with the cuts. `roof_layer_prisms` is uncut, and the framed section and `under_at` read it.
- A wall attached under a two cut stops at the level cut.
- The 3D view builds a cut roof from its pieces.
- A fascia hangs from the eave as it is cut (`fascia::eave_origin`): at the foot of the plumb face, or of the square face with its profile turned square to the slope. A roof switched to a two cut takes its fascias with it.
- IFC still writes plumb eaves. That's left to a follow-up, as said in the docs.

Format 22 note added. No bump.

## Tests

`rafter_cut_tests.rs`: each cut's faces and depths measured, a depth past the thickness clamped, the knife edge (no zero-area or NaN pieces, a finite 3D mesh, and a section image that draws), a wall attached under a two cut, and refusals. The full core library suite passed on cf5ad831 (4,516, hostile sweep included). On 99687b42, the roof, rafter cut and framing tests pass.

## Pictures

![Rafter Cut](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/roofs/rafter-cut.png)

The same eave with Plumb, Two Cut - Plumb and Two Cut - Square.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8zfbu1qapduRA8Wed
