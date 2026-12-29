<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_The grip strip and the worded Framing button are new in the last commits, and [a full run on them](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fpr-1269) is going in our fork. The version before them (a0f89e39) passed every Linux and Windows job on the new main (#1279): [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52484215825)._

## In short

Today the Layers table of a wall, floor or roof type is a plain list. Nothing in it says which end is the outside, and the buttons that move a layer are the words Out and In.

This change marks the two ends of the list (Exterior Side and Interior Side for a wall, Top Side and Bottom Side for the rest), replaces those buttons with a handle to drag each row by and a cross to take it away, and draws the build-up to scale beside the table, in the same order as the rows, with the core marked and the total written.

The payoff: you can read a type's build-up at a glance and see a mistake (a layer on the wrong side, a core that is too thin) before pressing OK.

![A stud wall's layers in feet and inches: the sides named, the core tinted, the build-up drawn to scale beside the rows](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/layers-editor/stud-wall-rev-light-2.png)

![The same wall in the dark theme](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/layers-editor/stud-wall-rev-dark-2.png)

![A floor type: Top Side and Bottom Side, with the total and the core's thickness](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/layers-editor/floor-rev-light-2.png)

## What changes

- The list starts and ends with a strip naming the side. Core rows (first to last Structure layer) are tinted and edged.
- Each row: a handle to drag it, Function, Material, Priority (in a project that goes by priorities), Thickness, Variable, and Framed on a Structure row only. Then Delete, a square button with a cross drawn in code. A layer is moved by dragging its handle, a strip down the row's left edge with six dots (in the accent on a core row); with no arrows, the Material column takes their room, so longer names fit.
- Framing, above the table, has a shorter picker and a worded button, Edit Framing Type…, in place of a square of three dots.
- Pointing between two rows offers a place to insert a layer there. Insert Layer on the heading still adds one on the outside.
- Beside the Layers heading, where they stay in sight: the total, and the core's thickness. In a project in feet and inches the total is also given in millimetres, and a new layer is half an inch.
- Beside the table: the layers drawn to scale with each material's colour and cut pattern, the core's bracket and the total. Pointing at a row lights its band and the other way round.
- The drawing starts at the top of the Construction group and the group's rows (Width, Framing) stand to its right, so it is as tall as the group (`typeprops::Table::beside`). Where the rows run past what the dialog shows, the drawing keeps to the part shown: the whole build-up stays in sight and the rows scroll beside it.
- The dialog of a layered type is 126 points wider (`typeprops::SECTION`). One editor serves walls, floors, hardscapes, roofs, ceilings, ramps and toposolids, so all of them get it.
- The drawing is laid out by a pure function (`layer_section::stack`) from the rows the dialog already holds; nothing is meshed. Each band's cut pattern is stroked each frame the dialog is drawn, as a material's swatch is; the dialog draws only when something moves.
- Between two rows the line lights under the pointer, and only its plus takes the click, so a click on the edge of a box never inserts a layer.

## Tests

`crates/ui-egui/src/tests/layer_editor.rs` (16 tests): the sides' names for a wall and a floor, the cross and no arrows, the Material column's room, the worded Framing button, insert between rows, dragging a row, total and core following what is typed, millimetres beside feet and inches, Framed on Structure rows only, the drawing beside the table, and the drawing's scale. An older test of reordering drags the handle.

On the last change, 346 nearby desktop tests pass. Lint is clean for the desktop crate.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF71HzkZRxQggEETFa9
