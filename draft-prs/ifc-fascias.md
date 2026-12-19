<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today a fascia (the trim board run along a roof's eave) shows in BIMCraft's views, but an IFC export leaves it out, as it does wall sweeps.

This PR writes each fascia as an `IfcCovering` of type `USERDEFINED` "FASCIA" belonging to its roof, with the body the 3D view draws, its angle and length, and its type. It carries the wall sweep export too, so fascias and sweeps go out the same way.

The payoff: roof trim reaches coordination and takeoff tools as real objects tied to their roof.

Draft, stacked on #941 (fascia tool) and #938 (wall sweep export): the diff here includes their commits until they merge. Review after those two.

## What it adds

- Everything in the wall sweep export PR (`ifc/coverings.rs`, the sweep tests and docs).
- Fascias: each of a roof's fascias is an `IfcCovering` `USERDEFINED` with object type `FASCIA`, one item for each run along its eaves.
  - IFC4 and IFC2x3: covers its roof through `IfcRelCoversBldgElements`. IFC4.3: the roof aggregates its fascias through its one parts relation, beside its sweeps' and framing's.
  - Angle is written in the file's plane angle unit (radians), and Length is the length the fascia itself reports (`fascia::length`).
  - A run on a gable writes nothing. Two fascias on one roof are two coverings.
- Docs: `docs/areas/ifc-exchange.md` (fascias next to wall sweeps), `levels-walls-roofs.md`.

## Tests

- `ifc_fascia_tests.rs`: 6 tests (covering and relation, one item per run, angle units and length, two fascias and a gable run, IFC2x3 and IFC4.3, the import round trip), plus the 15 wall sweep tests.
- On this tip, the IFC and fascia tests (`cargo test -p bimcraft-core --lib -- ifc_ fascia`) passed 175, failed 0. The one failure on the first run was the known link-test flake, and it passed on a rerun. Before the rebase, the full core library suite passed 4,435 (0 failed, 14 ignored) and the core integration tests passed 312.
- Known and not from this PR: rustc 1.97's clippy flags two older lints (`railings/path.rs` manual_range_contains, `render.rs` drop_non_drop), and one link test is flaky on the build machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9z6QUUkSbTXmnAtHe
