<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A Graphic Schedule draws each door and window type on its own, floating in its cell. Many offices draw a piece of the wall round it, so the opening reads as an opening and its casing and sill have something to sit on.

This adds that as an option: a tick box and one distance, such as 300 mm or 1'-0". It is off unless asked for, so schedules made before look as they did.

![Window and door schedules with 300 mm of wall round each opening](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-wall-around/door-window-schedules.png)

## What it does

- **In the editor.** Edit Graphic Schedule has **Show a piece of wall**, and **Wall on each side** in the project's units.
- **On the sheet.** That much wall shows in a light tone on each side and above, and below a window. A door's wall stops at the floor, drawn as a heavier line. The drawing is fitted into its cell together with its wall.
- **The opening is the real one.** A family that cuts its own shape in the wall, such as an arch, shows that shape. Casings, sills and heads that reach past the opening hide the wall behind them. A type with no family shows its plain opening, as before.
- **Command.** `graphic_schedule` takes `wall_around`, 0 to 3000 mm of the model. 0 takes it off.

It is worked out with the schedule's rows, so a sheet draws it again only when the model changes, never on a pan or a zoom (the window keeps the sheet's drawing in `paper.drawn`).

## Also fixed here

A flat board in a family (a casing, a sash, a door's rails) could be drawn with stray diagonal lines across it. Its front and back faces are split into triangles alike, and seen from the front the two splits were taken for a crease; so were those of two solids standing back to back, such as a sash's inside and outside halves. Edges are now told apart in depth, and each solid's are its own.

## File format

`wall_around` is written only where it is used. FORMAT stays at 40: a build without this leaves the value out, says so, and draws the schedule without its wall.

## Tests

- The wall's size for a door and a window; nothing stored or toned unless asked; the value kept through other edits, saved, read back and refused out of range.
- A family's own cut in the wall, a casing over the wall, a door whose cut starts under the floor, and one board, or two back to back, drawn with no diagonals.
- In the window: the tick box, its distance (greyed out until it is ticked), and taking it off again.

Run here, on Linux, on main as of e81377e0: every table test and this feature's window tests pass, and Clippy, the formatting and the translation check are clean on the whole workspace. The tests ran just before the last commit (two solids back to back); its case was drawn with the command line tool and is clean, and its test, with the full suites, is left to the checks here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5Yn38M6JJs7hEVvCu
