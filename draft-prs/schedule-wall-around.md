<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #872** (Graphic Schedule). The diff here includes its commits until it merges; only the last commits are new.

## In short

A Graphic Schedule draws each door and window type on its own, floating in its cell. Many offices draw a piece of the wall round it, so the opening reads as an opening and its casing and sill have something to sit on.

This adds that as an option: a tick box and one distance, such as 300 mm or 1'-0". It is off unless asked for, so schedules made before look as they did.

![Window and door schedules with 300 mm of wall round each opening](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-wall-around/door-window-schedules.png)

## What it does

- **In the editor.** Edit Graphic Schedule has **Show a piece of wall**, and **Wall on each side** in the project's units.
- **On the sheet.** That much wall shows in a light tone on each side and above, and below a window. A door's wall stops at the floor, drawn as a heavier line. The drawing is fitted into its cell together with its wall.
- **The opening is the real one.** A family that cuts its own shape in the wall, such as an arch, shows that shape. Casings, sills and heads that reach past the opening hide the wall behind them. A type with no family shows its plain opening, which is all #872 draws for one.
- **Command.** `graphic_schedule` takes `wall_around`, 0 to 3000 mm of the model. 0 takes it off.

It is worked out with the schedule's rows, so a sheet draws it again only when the model changes, never on a pan or a zoom (the window keeps the sheet's drawing in `paper.drawn`).

## Also fixed here

A flat board in a family (a casing, a sill, an arched frame) could be drawn with stray diagonal lines across it: its front and back faces are split alike, and seen from the front the two splits were taken for a crease. Edges are now told apart in depth. This is its own commit, so #872 can take it alone.

## File format

`wall_around` is written only where it is used. FORMAT stays as #872 has it: a build without this leaves the value out, says so, and draws the schedule without its wall.

## Tests

- The wall's size for a door and a window; nothing stored or toned unless asked; the value kept through other edits, saved, read back and refused out of range.
- A family's own cut in the wall, a casing over the wall, a door whose cut starts under the floor, and a board drawn with no diagonals.
- In the window: the tick box, its distance, and taking it off again.

Run here, on Linux: the engine's 4,126 tests and the window's 2,761 pass (25 more are marked ignored), including the bad-input sweep, and Clippy is clean on the whole workspace. Most of the engine's tests and all of the window's ran just before the last small change (a door's opening cut at its floor); the table tests, the bad-input sweep and Clippy ran on the final commit.

This stands on #872 and needs it first.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5Yn38M6JJs7hEVvCu
