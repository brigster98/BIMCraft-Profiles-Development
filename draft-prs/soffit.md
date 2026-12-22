<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #945** (roof gutters). Please take that one first. The diff here includes its commits until it lands. #958 and #960 build on this one.

## In short

BIMCraft can now hang fascias and gutters on a roof's eaves, but nothing models the soffit, the board that closes the underside of the overhang between the fascia and the wall. Today it has to be faked with a floor or a ceiling, which doesn't follow the roof or the walls and doesn't schedule as a soffit.

This PR adds roof soffits. A soffit is its own element, sketched in a plan like a floor. Its boundary can be drawn, or picked from the roof's edges and the walls' faces. Picked lines lock to what they were picked on, and the lock is shown as a padlock in the sketch that a click opens or shuts. A soffit has a layered soffit type, a level and a Height Offset From Level that sets its underside, and it can slope along a slope arrow.

The payoff is that an eave can be modelled as it's built: the fascia, the gutter, and the soffit run back from the fascia to the wall. When the roof or the walls move, the soffit follows them.

The fascia it builds on is in `main` (batch 19).

## What it adds

- **The element** (`Element::Soffit`, `soffit.rs`): a slab with an outline, openings, a sketch, a level, an `offset`, a `slope` and an `arrow`, plus `locks`, which pair each locked line with its roof edge or wall face. It has an id and a GUID like every element.
- **The command** `soffit {sketch | loops | boundary + openings, level?, type?, offset?, slope?, arrow?, picked?}`:
  - `sketch`: drawn lines, as for a floor.
  - `loops`: Pick Roof Edges and Pick Walls, each loop a list of picks (`{roof, edge}`, `{wall, face?}` or a drawn line). Each pick becomes the line it lies on, trimmed to meet the next.
  - `picked`: with `sketch`, the lines that lock, each by number or with what it was picked on (`{line, roof, edge}` or `{line, wall, face?}`).
- **Locks.** Only picked lines lock, and only when they lie along a roof's edge or a wall's face. A line locks to the roof edge or wall face it was picked on, never to another roof whose edge only lines up with it (two wings with their eaves on one line). A line named by number only locks to the edge or face it lies on and overlaps most. After every command (`soffit::keep`, run by the engine) each locked line moves onto its host where the host is now, and its neighbours stretch to meet it, so the soffit follows the roof and walls it was picked on. Undo takes both back together.
  - A roof whose footprint is drawn again takes each lock to the edge its line still lies along, even when the outline starts from another corner, and otherwise to the edge's new number (`fascia::remap_edges`).
  - A copied or pasted soffit keeps a lock only while its line still lies along the host. Otherwise it locks to what it lies along now (the roof copied with it) or lets go. It is never pulled back to the original roof.
  - A deleted host leaves its line where it was, unlocked.
  - A flipped wall keeps the soffit on the side it was on: the lock takes the face now there.
  - `modify {locks}` and `edit_boundary {picked, unlocked}` lock and unlock lines.
- **Height Offset From Level sets the underside** (a 4" soffit at 10'-0" has its bottom face at 10'-0"). The top is the type's thickness above it, measured plumb across the slope. Without an `offset`, a soffit picked on a roof starts at the underside of the first eave picked, otherwise at its level.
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
  - Pick Walls takes the finish face on the clicked side. With the Options Bar's Extend into wall (to core) it takes the core face, and Offset is measured from whichever face is taken.
  - One eave's strip needs four picks and no trims: a wall picked across two roof edges that the eave between them already joins runs on to both, and they are cut there. A ring of picks round a whole house is left as picked.
  - The first eave picked sets Height Offset From Level to its underside, until a height is typed. Picking an eave at another height says which one the soffit stays at, and the next sketch starts at 0 again.
  - Started in a 3D view or a section, the tool says in the error box to open a plan. An Undo in a sketch clears the error it answers.
  - The Options Bar has Height Offset From Level, a Lock checkbox (whether picks come in locked), and the Slope while a slope arrow is drawn.
  - The line just picked, and each selected line that lies along a roof edge or wall face, shows a padlock outside the loop. It is shut when locked and open on a drawn line, and a click on it switches. What the line lies along is drawn dashed.
  - Properties lists Level, Height Offset From Level, Slope, Perimeter, Area, Volume and Thickness.
  - There is an original Soffit icon at 16 and 32 px.
- **The sketch ribbon** (Mode first, a Draw gallery, a Set Offset panel for Pick Walls, and no Overhang box for a sketched roof) is in its own PR, stacked on this one.
- **Docs**: `docs/areas/levels-walls-roofs.md` (the soffit paragraph), ROADMAP and the module map.

Left out: Room Bounding, Join Geometry with walls and roofs, locks on curved walls or curved lines, and picking in the 3D view.

## Screenshots

Pick Roof Edges and Pick Walls make the boundary (light, dark):

![Soffit sketch, light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/0644537a8dad9bdecb1e55e0e4170ac483442e2b/soffit/soffit-sketch-bimcraft-light.png)

![Soffit sketch, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/0644537a8dad9bdecb1e55e0e4170ac483442e2b/soffit/soffit-sketch-bimcraft-dark.png)

A picked line's padlock shut and a drawn line's open, with what each lies along drawn dashed:

![Soffit padlocks, light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/0644537a8dad9bdecb1e55e0e4170ac483442e2b/soffit/soffit-padlock-bimcraft-light.png)

![Soffit padlocks, dark UI on a light canvas](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/0644537a8dad9bdecb1e55e0e4170ac483442e2b/soffit/soffit-padlock-bimcraft-dark-light-canvas.png)

Pick Walls:

![Pick Walls](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/0644537a8dad9bdecb1e55e0e4170ac483442e2b/soffit/soffit-pickwalls-bimcraft-light.png)

A slope arrow, and the soffit in 3D:

![Slope arrow](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/0644537a8dad9bdecb1e55e0e4170ac483442e2b/soffit/soffit-arrow-bimcraft-light.png)

![Soffit in 3D](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/0644537a8dad9bdecb1e55e0e4170ac483442e2b/soffit/soffit-3d-bimcraft-light.png)

## Tests

On the tip:

- `bimcraft-core`: the whole suite passes, 4,933 unit tests (the sweep of bad input over every command among them) and 322 integration tests. 20 of them are the soffit's: locks following their hosts, a flipped wall, copies, a roof outline given again, and the height an eave gives.
- `bimcraft-ui-egui`: 3,120 pass. The 7 that fail need a graphics card, which the machine they ran on doesn't have.

`cargo fmt --check`, `cargo +1.100 clippy --workspace --all-targets -- -D warnings` (the toolchain upstream CI uses) and `cargo i18n check` are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6nfUuM82r6nZUjTP3
