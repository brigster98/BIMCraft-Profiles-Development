<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today a wall sweep (a cornice, a band, a water table: a profile run along a wall's face) shows in BIMCraft's 3D view, plans and sections, but an IFC export leaves it out, so anyone opening the IFC in another tool sees bare walls.

This PR writes each sweep as its own IFC product: an `IfcCovering` of type `MOLDING` that covers its wall, with the same body the 3D view draws (mitres, returns, cuts at doors and windows), a type per profile, its material, and property sets that say how it was made. IFC4, IFC4.3 and IFC2x3 each get the relation their schema wants.

The payoff: trim comes through to coordination, rendering and quantity tools as real, countable objects tied to the wall they belong to, not lost and not fused into the wall's body.

Based on main at `d7535715`; it touches no open PR. (A follow-up for roof fascias stacks on the fascia tool's PR and is opened separately.)

## What it adds

- `ifc/coverings.rs`: each of a wall's sweeps is a product of its own, never part of the wall's body.
  - IFC4: `IfcCovering` `MOLDING`, covering its wall through `IfcRelCoversBldgElements` (one per wall), in the wall's storey.
  - IFC2x3: `USERDEFINED` with object type `MOLDING` (MOLDING is new in IFC4); the covers relation carries its owner history.
  - IFC4.3 deprecates the covers relation, so there the wall aggregates its sweeps through its one `IfcRelAggregates` (the same one that holds its framing members and bars).
  - Revit's own default is an `IfcBuildingElementProxy`; we chose the covering because IFC defines a covering as an element that depends on the one it covers and lists moldings among them. A profile family's Export to IFC As (`family {ifc: {class, ...}}`, like Revit's IfcExportAs) still overrides it, and then the sweep covers nothing and sits in the storey.
- GlobalId is the sweep's own GUID, so removing another sweep changes none. Name `Profile : Type`, Tag its id.
- Body: the pieces the 3D view draws (`sweeps::built_each`), each a closed triangulated face set (a faceted B-rep in IFC2x3). A sweep that can't be built writes nothing.
- One `IfcCoveringType` per profile type. Material: its own, else the wall's look.
- `Pset_CoveringCommon` (Reference, and Status in a phased project), `BIMCraft_WallSweep` (Profile, Type, Host, Face, Height or Along, Offset, Flip, Vertical, StartOffset, EndOffset) and `BIMCraft_CoveringQuantities` (Length, CrossSectionArea, NetVolume).
- Import: a covering that isn't a ceiling comes back as a generic component of its class, also as an IFC4.3 part. The profile family isn't in the file, so a sweep doesn't come back as a sweep.
- Docs: `docs/areas/ifc-exchange.md` (Wall sweeps), `ifc-import.md`, `levels-walls-roofs.md`; CLAUDE.md map line for `ifc/coverings.rs`, within the word budget.

## Tests

- `ifc_sweep_tests.rs`: 15 tests, all passing. They check, through the STEP output: the covering, its relation and storey in each schema; that its body is where the 3D view draws it; GlobalIds stay stable when another sweep is removed; the wall's own body is unchanged; an unbuildable sweep writes nothing; a sweep at a shared origin moves with its wall; one covering type per profile type; materials.
- IfcOpenShell checks of a real 44-wall house project with 132 sweeps: the IFC4 and IFC4.3 exports validate with 0 issues. In all three schemas, all 132 coverings sit on their walls with 0 geometry failures, at the heights the model gives. IFC2x3's validator results aren't claimed here.
- Known and not from this PR: rustc 1.97's clippy flags two older lints (`railings/path.rs` manual_range_contains, `render.rs` drop_non_drop), and one link test is flaky on the build machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9z6QUUkSbTXmnAtHe
