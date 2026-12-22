<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today, when you open a Revit file in BIMCraft, a wall sweep (a cornice, a chair rail, a baseboard) comes in only as a lump of triangles in a generic family. It looks right, but it isn't a sweep: you can't change its profile, its height or its ends, it doesn't follow its wall, and an IFC export writes it as a generic object instead of a molding on its wall.

This PR rebuilds each sweep as a real BIMCraft wall sweep wherever the file says enough. It finds the wall the sweep runs along, cuts the sweep's solid square to recover its profile as a profile family, and works out its height, offset and ends. Then it checks the rebuilt sweep against the file's solid. Any sweep that doesn't match comes in exactly as it does today, with a note that says why.

The payoff: sweeps imported from Revit become editable, they move with their walls, and they export to IFC as moldings on their walls (#938). Nothing is worse than before, because every miss falls back to today's result.

It builds on the IFC export of wall sweeps (#938), which is now merged, so the diff against `main` is the import alone.

## How a sweep is rebuilt

- The record's reference lists name the sweep's walls, its profile (a family type with a name entry) and its material. That reading is rvt-rs's finding RE-69 at `13ede98b`; the finding was read, and no code was ported. A provenance row in `docs/rvt-provenance.md` covers it.
- The sweep is also looked for on walls whose faces run where its solid stands, because the lists don't always name every wall. For example, a sweep round a chimney can name three of its four sides. A face drawn twice is used once.
- The profile is the file's solid cut square to the face where the sweep runs longest. Its origin is put at the wall's face and the cut's lowest point. Finely faceted curves are redrawn as lines a profile family accepts. Each outline gets one profile family (`Name (2)` for a second outline), and a mirrored outline is the same family flipped.
- Height, offset, start offset and end offset come from where the solid lies on each wall. A sweep along several walls becomes one sweep on each, mitred where they meet.
- A sweep whose square ends don't match is tried with its free ends returned into the wall, at its start, its end or both.

## How it's checked

The file's triangles aren't consistently wound, so no volume is compared. Instead, each rebuilt sweep, as the model builds it, must match the file's solid in three ways:

- Each side of the two bounding boxes is within 2 mm.
- The area of their faces is within 5%, each face counted once. This catches a piece that one side has and the other lacks.
- Upright cuts along the sweep and near its ends hold the same area within 2%. Each cut counts only what lies within the sweep's reach of its own face.

Sweeps are checked alone first, then together. Sweeps that fail together are taken off until the rest hold, and each one taken off is tried again with those kept. Each wall is built once per check.

## Left out, with the reason in the import notes

These fall back as today, each with a note saying why:

- vertical sweeps;
- returns at other angles or at doors and windows;
- whether the file cuts a sweep at a door or window (its Cut by Inserts);
- sweeps on curved, slanted or profiled walls;
- profiles the model refuses because they cross themselves.

Reveals are listed as not read. The file's Offset From Level can differ from the imported height where the profile family's origin was drawn elsewhere.

## Results on a real project

On a residential project with 228 wall sweeps, 25 come in as BIMCraft sweeps (10 of them along several walls, mitred), and the rest fall back as before. Its IFC4 export validates with 0 IfcOpenShell issues, with 49 moldings on their walls and 0 geometry failures. The largest remaining group (93) misses the file's box by about the profile's depth at one end, at corners. That is the next thing to read.

## Tests

- `crates/rvt/src/tests/sweeps.rs`, 11 tests: a straight sweep on each face; off the face and short of its ends; mirrored and reused profiles and an unnamed one; fallback with the reason; material; reveals; hostile shapes; round a corner, with its lists naming both walls or only one; a profile of sub-millimetre facets; a sweep that fails only beside a neighbour that falls back, and family names kept apart from generic's; returns at the start, the end or both.
- Core: `cut_upright`, `face_run`, `built_sweep` and `built_sweeps`, tested in `wall_sweep_tests.rs`.
- `cargo test --workspace`: core 4,499 plus its integration tests (`agent_docs` included) and every other crate pass. The only failures are the 7 desktop tests that need a graphics adapter, which the build machine lacks. `cargo +1.100.0 clippy --workspace --all-targets -- -D warnings` is clean. `cargo i18n check` passes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9z6QUUkSbTXmnAtHe
