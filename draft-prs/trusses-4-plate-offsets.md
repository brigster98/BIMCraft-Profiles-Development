<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #969** (rafter cuts), which depends on #968 and #967. Please take those first. The diff here includes their commits until they land. #971 builds on this one.

## In short

In BimCraft every eave of a roof sits at one height. Real houses often have eaves at different heights, for example a raised plate on one side or split-level plates. This PR gives each footprint line a Plate Offset From Base.

This PR adds `plate_offsets`, one value per edge, that raises or lowers that eave while its slope still rises from it. The hips and valleys still meet. `Model::eave_height(r, edge)` gives each eave's own height, for a fascia or gutter on that eave. The desktop also gets Properties rows for the framing type's Size, Species and Grade and the roof's Rafter Cut and Fascia Depth, from the two PRs below.

How it works: an edge raised by D is the same plane as that edge moved out by D over its slope at the lowest height. So one weighted straight skeleton of the moved footprint gives every face, and each face is cut back to the footprint. That moved-edge skeleton is the helper #949 (the half-hip ridge fix) uses for its mitred tops, so the two share `skeleton_over_moved`.

The second of three roof improvements, between #969 and #971. The roof mitre fix it also builds on (#949) is in main.

## What it adds

- `Roof.plate_offsets`: mm for each edge, numbered as `gables` are. It's empty by default and is left out of the file then.
- `Model::eave_height(r, edge)` and the shared `edge_plate` rule. A gable edge has no eave, so it takes no plate offset.
- `edit_boundary` keeps each offset with its edge, as it keeps slopes.
- Refused, naming what to fix: a list of the wrong length, a value that isn't finite within ±MAX_COORD, offsets on an extrusion roof, two edges in one line at different heights ("edges 0 and 1 run in one line…"), and a footprint that would fold over itself ("raise edge 2 so far…").
- #949's mitred tops take each eave's plate into their rise, so two pitches, a plate offset and a two cut together still mitre and cut.
- Desktop Properties rows for the framing type and the roof's Rafter Cut and Fascia Depth. Picking a two cut keeps the Fascia Depth the roof has; a roof that has none starts with its fascia's height, or half its thickness.
- Edit roof pitches lists each sloping edge with its pitch and its plate offset, and applies both in one step. An edge is picked by its row, by its name in the view or by clicking it.
- The roof tools' Slope box takes `8/12` or `50%` as well as degrees, and an imperial project shows a whole pitch as `8:12`.
- A fascia hangs from its own eave's height (`eave_height`), a raised one included, under every Rafter Cut.
- An eave ends where its own slope does. `Model::eave_extents` gives that stretch, and fascias and two cuts keep to it.
- Each slope of a roof with plate offsets is one face on any footprint. An L or another footprint that isn't convex is cut piece by piece and the pieces joined again (`geom::joined`), so the plan shows no lines across a slope and framing sees whole slopes.
- Every Properties drop-down now shows its whole value as a hover tip when the value is too wide for its column ("Two Cut - Plumb" was cut short at the palette's usual width), and no tip when it fits.

## Tests

`roof_plate_tests.rs`: no offsets leave the roof as it was; all raised alike raises the whole roof; a raised eave and a lowered eave, with every point covered by exactly one face; the remap through `edit_boundary`; each eave's height against the built underside (with an overhang, a raised edge and a gable); the refusals; and two pitches with a plate offset and a two cut. Full core suite on 2802a612: 4,545 library tests and 321 integration tests passed. Desktop: 2,969 passed, and the only failures were the 7 tests that need a graphics card. After the advisor's last fixes (56f1c2b3), 256 roof, rafter cut, framing, fascia and gutter tests pass, and so does the hostile-input sweep.

## Pictures

![Plate Offset From Base](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/roofs/plate-offset.png)

One eave raised on its own; the hips and valleys still meet.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8zfbu1qapduRA8Wed
