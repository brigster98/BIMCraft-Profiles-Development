<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Dimensioning to a wall is a fight today. A wall has many lines close together, and whichever is nearest the pointer wins, whatever Prefer says. Once a dimension has picked up the wrong face, it is hard to get rid of it: nothing shows which lines the dimension has, and clicking near one usually adds another.

Now a click on a wall always takes the line Prefer names, and Tab reaches the rest. While a dimension's references are edited, the lines it has are lit, and a click on a lit one takes it out.

From the first pick on, a half-toned dimension follows the pointer, so its length and place show before the next click. A selected dimension also has two grips on each witness line: one changes what it measures to, the other how far from it the line starts.

## Pictures

![A selected dimension with a filled grip on its line and an open grip at the start of each witness line](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dimension-witness/pr-grips-light.png)

A selected dimension. The filled grip changes what a witness line measures to, the open one how far from it the line starts.

![A dimension's references being edited, with the lines it measures to lit in the walls and the window](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dimension-witness/pr-editing-light.png)

Editing its references. The lines it has are lit, and a click on one takes it out.

![A grey dimension string running from a wall to the pointer, reading 2200](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dimension-witness/pr-following-light.png)

The string that follows the pointer after the first pick.

## What changes

- **Prefer wins.** However near another of the wall's lines is, a click takes the one Prefer names. Tab goes on to every other line across the wall, nearest first, and the first press already moves. It is the same in sections and elevations, where a wall's top or bottom right under the pointer is taken as it is.
- **The line itself turns blue.** What a click would take lights up as it is drawn, in its own place and as thick as it shows, with no strip on top of it. The lines already picked, and those an edited dimension has, light the same way. Where nothing is drawn, as at a wall's centre, a thin blue line stands there instead. Sections and elevations do the same, and no longer tint the whole wall under the pointer, which also lit walls that can't be measured to. There, a line is taken from either side of it: a door's side from just outside the opening too, with a wall behind it.
- **Doors and windows.** Tab reaches the centre and both sides from near any of them.
- **Prefer starts on Faces of core**, is remembered between starts, and is in the Options Bar while a dimension is selected or its references are edited too.
- **A dimension string follows the pointer.** After the first pick, a half-toned string runs from it to the pointer, with its length. Over something it can measure to, it shows the dimension that click would make. It is painted over the drawing, which isn't drawn again as the pointer moves. In plans, sections and elevations.
- **Edit Dimension References.** Every line and point the dimension has is lit. A click on one takes it out, and Tab reaches them too. The dimension's numbers and padlocks step aside meanwhile, so they don't take the click, and the dimension is shown as it is so far. Finish and Cancel stand in the Options Bar.
- **The filled grip, on the dimension line.** Drag it onto something else to measure to that, with the new numbers shown in place of the old; over a wall it follows Prefer, and Tab steps on while the button is down. Click it to go on to the next line of the same element: a wall's centre, faces and core faces, or a door's or a window's centre, left and right. Clicking again in the same place goes on stepping, though the grip has moved. Right-click it for Delete Witness Line, while two others are left.
- **The open grip, at the witness line's start.** Drag it to set that witness line's own gap. The others keep their type's.
- The `dimension` command takes the same gaps as `gaps`, each a reference and a length in millimetres, or null for the type's.
- File format 47, for the gaps. Older files open as before.

## Not in it

- 3D views keep the grips they had, without the gap grip or the click, and the preview they had.
- Sections and elevations have the picking, not the grips.
- A locked, equal or pinned dimension has no grips, as before.

## Checked

Tests go with each change: picking with each Prefer, Tab, both grips, the click, the menu, and the gaps through copies, edits, undo and a file. The tests round dimensions pass in the engine and the window, Clippy 1.101 and the catalogs are clean, and the pictures were looked at in light and dark.

The full CI passed on every Linux and Windows job at 2044ffd2, #1243's last commit, which holds all of this one, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52310992463). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9THzwg3t767GbRUUB
