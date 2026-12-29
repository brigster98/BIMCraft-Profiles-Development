<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Wall: Reveal cuts a groove into a wall. Its large icon draws the groove in light blue and white, so it can read as a strip stuck onto the wall, much like the Wall: Sweep icon beside it.

This PR darkens the inside of the groove, so it reads as cut in. It also turns two red error messages into plain notes, for moments when nothing has gone wrong: a second click on the same spot, and starting the tool in a floor plan.

## What it does

- **The icon:** the same drawing with three fills changed. The back and the end of the groove are dark, and its lower face is light blue. The small icon is unchanged.
- **A second click on the same spot:** the tool stays on after a click, so a double click tries to cut the same groove twice. It still cuts only one. The message is now a note, "This wall already has this reveal at" and the height, instead of a red error.
- **Starting it in a plan:** the tool places in a 3D view, a section or an elevation. Starting it in another view now says so as a note, with "Open one to go on." A click in such a view is still refused in red.

![The Wall: Sweep and Wall: Reveal icons before and after, light and dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-reveals/reveal-icon.png)

## Tests

- The reveal tool's tests cover both notes. They and the icon tests pass (20), and clippy on the desktop crate and the translation check are clean.
- The CI passed on every other Linux and Windows job at 6a220b8b, run in our fork; the core on Windows was cut off at its 2 hour limit after its main suite had passed (6,498 tests): [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52397603284). Before main at cd72e63d was merged in, every Linux and Windows job passed, that one included, at 25f02916: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52161258446).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8HFxxBDg4UMNsF4hC
