<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
## In short

BIMCraft can now hang fascias and gutters on a roof's eaves, but nothing models the soffit, the board that closes the underside of the overhang between the fascia and the wall. Today it has to be faked with a floor or a ceiling, which doesn't follow the roof or the walls and doesn't schedule as a soffit.

This PR adds roof soffits the way Revit has them. A soffit is its own element, sketched in a plan like a floor. Its boundary can be drawn, or picked from the roof's edges and the walls' faces. Picked lines lock to what they were picked on, and the lock is shown as a padlock in the sketch that a click opens or shuts. A soffit has a layered soffit type, a level and a Height Offset From Level that sets its underside, and it can slope along a slope arrow.

The payoff is that an eave can be modelled the way Revit users do it: the fascia, the gutter, and the soffit run back from the fascia to the wall. When the roof or the walls move, the soffit follows them.

Draft, stacked on #941 (Roof: Fascia, ready for review) and #945 (Roof: Gutter, draft). The diff here includes their commits until they merge, so please review it after those two.

## What it adds

- **The element** (`Element::Soffit`, `soffit.rs`): a slab with an outline, openings, a sketch, a level, an `offset`, a `slope` and an `arrow`, plus `locks`, which pair each locked line with its roof edge or wall face. It has an id and a GUID like every element.
- **The command** `soffit {sketch | loops | boundary + openings, level?, type?, offset?, slope?, arrow?, picked?}`:
  - `sketch`: drawn lines, as for a floor.
  - `loops`: Revit's Pick Roof Edges and Pick Walls, each loop a list of picks (`{roof, edge}`, `{wall, face?}` or a drawn line). Each pick becomes the line it lies on, trimmed to meet the next.
  - `picked`: with `sketch`, the lines that lock, each by number or with what it was picked on (`{line, roof, edge}` or `{line, wall, face?}`).
- **Locks, as Revit's.** Only picked lines lock, and only when they lie along a roof's edge or a wall's face. A line locks to the roof edge or wall face it was picked on, never to another roof whose edge only lines up with it (two wings with their eaves on one line). A line named by number only locks to the edge or face it lies on and overlaps most. After every command (`soffit::keep`, run by the engine) each locked line moves onto its host where the host is now, and its neighbours stretch to meet it, so the soffit follows the roof and walls it was picked on. Undo takes both back together.
  - A roof whose footprint is drawn again takes each lock to the edge its line still lies along, even when the outline starts from another corner, and otherwise to the edge's new number (`fascia::remap_edges`).
  - A copied or pasted soffit keeps a lock only while its line still lies along the host. Otherwise it locks to what it lies along now (the roof copied with it) or lets go. It is never pulled back to the original roof.
  - A deleted host leaves its line where it was, unlocked.
  - `modify {locks}` and `edit_boundary {picked, unlocked}` lock and unlock lines.
- **Height Offset From Level sets the underside**, as Revit 2027 does (checked there: a 4" soffit at 10'-0" has its bottom face at 10'-0"). The top is the type's thickness above it, measured plumb across the slope.
- **Slope**: `slope` in degrees along a slope `arrow`, or a sketch line with `defines_slope`. The slope is capped at ±75°, as a roof's is.
- **Soffit types** (`types.soffit`, `type {category: soffit}`): layered like floor types. A new project has `Soffit - 19mm`, a 3/4" board.
- **Drawn**:
  - In a floor plan, cut or seen below the cut.
  - In a ceiling plan, up to the view range's top.
  - In 3D, in the ceiling colour.
- **Quantities**: `elements` gives `thickness`, `area_m2`, `perimeter_m` and `volume_m3`, and schedules list soffits as "soffit".
- **IFC**: an `IfcCovering` of type `.USERDEFINED.` `Soffit`, with `Pset_CoveringCommon` and `Qto_CoveringBaseQuantities`.
- **Carried by** move, rotate, mirror, scale, copy, Change Base Level and Insert from File. Groups refuse a soffit, because it follows its hosts.
- **Refused**, with a message that says what to fix:
  - a slope past ±75°;
  - a slope with no arrow;
  - `picked` without a sketch, or naming a line the sketch doesn't have;
  - a type that isn't a soffit type;
  - unusable numbers.
- **The desktop**:
  - Roof: Soffit sits first after the rule in the Roof drop-down, before Fascia and Gutter. It opens Create Soffit Boundary in a plan or a ceiling plan.
  - The Draw panel starts with Boundary Line and Slope Arrow, and the shapes are followed by Pick Walls and Pick Roof Edges.
  - Pick Roof Edges lights the roof edge under the cursor along its whole length in the pre-selection colour, with no halftone preview, and a click puts a line on it.
  - Pick Walls takes the finish face on the clicked side. With Extend into wall (to core) it takes the core face, and Offset is measured from whichever face is taken.
  - The Options Bar has Height Offset From Level, a Lock checkbox (whether picks come in locked), and the Slope while a slope arrow is drawn.
  - The line just picked, and each selected line that lies along a roof edge or wall face, shows a padlock outside the loop. It is shut when locked and open on a drawn line, and a click on it switches. What the line lies along is drawn dashed.
  - Properties lists Level, Height Offset From Level, Slope, Perimeter, Area, Volume and Thickness.
  - There is an original Soffit icon at 16 and 32 px.
- **The sketch ribbon, as Revit's** (for every sketch, not only soffits):
  - Mode (Cancel over Finish) comes first.
  - The Draw shapes sit in a 5×3 gallery with scroll arrows.
  - Pick Walls shows a Set Offset panel (Extend Into Wall, Offset), and a roof footprint's Pick Walls shows Slope and Create Roof panels.
  - The pick icons are new, and tooltips have a bold name line over their description.
  - A roof sketched by footprint no longer has an Overhang box on the Options Bar, and Finish sends `overhang: 0`. A sketched roof's line is its edge, as Revit draws it and as agreed with the trusses work, so a picked wall's offset sets the overhang instead. `tests/contour.rs` now expects 0 where it expected 500.
  - This sketch ribbon work will move to a PR of its own before this one is marked ready.
- **Docs**: `docs/areas/levels-walls-roofs.md` (the soffit paragraph), ROADMAP and the module map.

Clean-room: the behaviour comes from Autodesk's public help pages and from checks the author made in Revit 2027. No Autodesk content is copied, including the tooltips, which are our own wording.

Left out: Room Bounding, Join Geometry with walls and roofs, locks on curved walls or curved lines, and picking in the 3D view.

## Screenshots

Pick Roof Edges and Pick Walls make the boundary (light, dark):

![Soffit sketch, light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/b00fdc975579bd8b638dcebc3033d6fc9d8e2bd6/soffit/soffit-sketch-bimcraft-light.png)

![Soffit sketch, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/b00fdc975579bd8b638dcebc3033d6fc9d8e2bd6/soffit/soffit-sketch-bimcraft-dark.png)

A picked line's padlock shut and a drawn line's open, with what each lies along drawn dashed:

![Soffit padlocks, light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/b00fdc975579bd8b638dcebc3033d6fc9d8e2bd6/soffit/soffit-padlock-bimcraft-light.png)

![Soffit padlocks, dark UI on a light canvas](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/b00fdc975579bd8b638dcebc3033d6fc9d8e2bd6/soffit/soffit-padlock-bimcraft-dark-light-canvas.png)

Pick Walls with the Set Offset panel:

![Pick Walls](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/b00fdc975579bd8b638dcebc3033d6fc9d8e2bd6/soffit/soffit-pickwalls-bimcraft-light.png)

A slope arrow, and the soffit in 3D:

![Slope arrow](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/b00fdc975579bd8b638dcebc3033d6fc9d8e2bd6/soffit/soffit-arrow-bimcraft-light.png)

![Soffit in 3D](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/b00fdc975579bd8b638dcebc3033d6fc9d8e2bd6/soffit/soffit-3d-bimcraft-light.png)

## Tests

- `bimcraft-core` on the tip: the 64 soffit, fascia, gutter and `hostile_params_never_panic_or_break_the_model` tests pass, and `agent_docs` passes. The soffit tests include four for review findings: a pick locked to the roof picked when another roof's edge lines up with it, a wall pick next to a far roof in line with it, a copied soffit (alone, and with its roof), and a roof outline given again from another corner.
- `bimcraft-ui-egui`: the whole library passed before the gutter branch was merged in (2,990 passed; the 7 tests that need a graphics card fail in the cloud machine, as on main). On the tip, the 353 soffit, sketch and pick tests pass.

`cargo fmt --check` is clean, and `cargo +1.100 clippy --workspace --all-targets -- -D warnings` (the toolchain upstream CI uses) is clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6nfUuM82r6nZUjTP3
