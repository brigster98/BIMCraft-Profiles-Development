<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
## In short

When you sketch a floor, a roof or a soffit, the ribbon shows a sketch tab. Today its Finish and Cancel buttons sit at the far right, its drawing shapes are one long row, and the options of Pick Walls (how far the line sits from the wall, and whether it runs on the wall's finish or its core) are only on the Options Bar over the view.

This PR lays that tab out the way Revit users expect. Mode comes first, with Cancel over Finish. The drawing shapes sit in a compact gallery of five by three with scroll arrows. While Pick Walls is on, its options become ribbon panels: Set Offset for a floor and a soffit, and Slope and Create Roof for a roof by footprint.

The payoff is that someone coming from Revit finds Finish, the shapes and the Pick Walls options where their hands already go, and a roof picked from walls with an overhang meets those walls at its base height, with its eaves hanging lower.

Draft, stacked on the Roof: Soffit PR (which stacks on Roof: Fascia and Roof: Gutter). The diff here includes their commits until they merge, so please review it after those.

## What it changes

The layout changes are ribbon-only (`Profile::Rev`): the Tools palette layout keeps its lists and keeps Pick Walls' options on the Options Bar, where a roof's now reads Overhang. Two changes apply in both layouts: a sketched roof takes its overhang from Pick Walls only, and every tooltip in the app written as "Name: what it does" now shows its name in bold over the description.

- **Mode first.** In a sketch, the Mode panel is the first panel after Select, with Cancel Edit Mode (red) over Finish Edit Mode (green) (`BimApp::mode_panel`, `sketch::mode_button`). Edit Boundary stays at the Modify tab's right end.
- **Draw gallery.** The sketch's shapes stand five across and three down in a darker well, the rest two scroll arrows away (`ribbon::gallery`, `Drawing::gallery_top`). Pick Walls and Pick Roof Edges are in it, with icons of their own.
- **Pick Walls' panels**, shown while Pick Walls is on or a line it placed is selected (`BimApp::pick_walls_panels`, `pick_on_ribbon`):
  - a floor's and a soffit's **Set Offset**: Extend Into Wall, and Offset;
  - a roof footprint's **Slope**: Define Slope, for the lines picked next and the ones selected;
  - a roof footprint's **Create Roof**: Extend Into Wall, and Overhang.
  - Extend Into Wall puts the line on the wall's core face, and the offset or overhang is then measured from there. Pick Roof Edges adds no panel.
- **A sketched roof ends at its sketch.** Finish used to add the Options Bar's Overhang to every sketched footprint, on top of where the lines were drawn. A sketch's lines are now the roof's edges (`overhang: 0`), and the sketch's Options Bar has no Overhang of its own; Pick Walls' Overhang is what sets a line out from its wall. The Roof tool that takes its outline from the walls keeps its Overhang.
- **A roof picked with an Overhang meets its walls at its base height.** When every line of the footprint was picked with the same Overhang, Finish sends the lines on their walls' faces and that value as the roof's `overhang` (`BimApp::picked_overhang`), so the eaves hang lower by overhang x tan(slope), as in Revit. Lines picked with overhangs that differ stay the roof's edges at its base height, and the status bar says so: a roof has one overhang until its edges get their own.
- **Picked lines stay picked at joined corners.** A picked line run on to its neighbour's at a corner was taken for a line moved by hand and lost its wall (`Sketch::forget_moved_picks`); it now keeps it, so changing the Offset or Extend Into Wall afterwards moves the whole picked loop.
- **Edit Boundary of a roof** reads Overhang and shows the roof's panels, as a new roof's sketch does.
- **Tooltips.** A button's tip written as "Name: what it does" shows the name in bold over the description (`tooltip` in `lib.rs`). Any other tip shows as written.
- **Icons**: Pick Walls, Pick Roof Edges, Extend Into Wall and Define Slope, drawn for this PR at 16 and 32 px.

Everything is original work: the layout follows Revit's, but no Autodesk icon or text is copied.

## Not in this PR

- Span Direction on a floor's Draw panel, and the Work Plane panel.
- Boundary Line and Slope Arrow as a stack on a roof's Draw panel.
- The gallery scrolling by itself to the shape in use.

## Tests

`crates/ui-egui/src/tests/sketch_ribbon.rs`: the gallery's five by three and its scrolling; Mode before Draw with Cancel over Finish; the soffit's, the floor's and the roof's panels and what they set; the two-line tooltip. `tests/contour.rs`: a sketched roof takes no extra overhang. A roof picked on four walls with a 500 overhang has `overhang` 500, its eave 500 x tan(slope) under its base height and its lines' picks kept at the corners; one picked with two overhangs keeps its lines and says so. Three older tests follow the new layout (the cloud and Run Script tooltips, Mode's place).

Looked at in the three looks and both layouts (`sketch_ribbon_shots`, ignored, `BIMCRAFT_SHOTS=dir`).

## Screenshots

![Pick Walls in a sketch: the ribbon's Mode, Draw and Set Offset panels](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/3dc3d5385fd8405d55855f0b9a11a7dc5312a38e/sketch-ribbon/sketch-ribbon-pick-walls.png)

![The Extend Into Wall icon](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/3dc3d5385fd8405d55855f0b9a11a7dc5312a38e/sketch-ribbon/extend-into-wall-icon.png)

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8ieSYfB2DjMgKAkBd
