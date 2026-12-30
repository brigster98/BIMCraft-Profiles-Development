<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_The first part of this pull request, the sides named and the layers drawn to scale, went into main with #1296. This is what was left: a small change to the same table. The full CI passed on every Linux and Windows job on the new main at 37e79dbd, run in our fork: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52651570603). It doesn't show green because its macOS jobs never got a machine._

## In short

In the Layers table of a wall, floor or roof type, a layer can be moved by small arrows or by faint dots at its left. The arrows take the room a long material name needs, the dots are easy to miss, and so is the square of three dots that opens the framing type.

This makes the dots a clear strip to drag each row by, takes the arrows out and gives their room to the Material column. Framing gets a button that says what it does: Edit Framing Type…

The payoff: longer material names fit, and the two controls people looked for can be seen.

![A stud wall's layers: a strip to drag each row by, the core's in the accent, and the worded Framing button](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/layers-editor/stud-wall-rev-light-2.png)

![The same wall in the dark theme](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/layers-editor/stud-wall-rev-dark-2.png)

![A floor type](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/layers-editor/floor-rev-light-2.png)

## What changes

- Each row's handle is a strip down its left edge with six dots, in the accent on a core row, with a tip: Drag to move this layer.
- The up and down arrows are gone; dragging the handle is the way to move a layer. The cross that takes one away stays.
- The Material column takes the arrows' room.
- Framing, above the table, has a shorter picker and a worded button, Edit Framing Type…, in place of a square of three dots (`typeprops::picker_with_button`).

One editor serves walls, floors, hardscapes, roofs, ceilings, ramps and toposolids, so all of them get it.

## Tests

`crates/ui-egui/src/tests/layer_editor.rs`: no arrows and the cross, the Material column's room, the worded Framing button. Older tests of reordering drag the handle. On the new main 50 nearby desktop tests pass, and formatting and the translation check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF71HzkZRxQggEETFa9
