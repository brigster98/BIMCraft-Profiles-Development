<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1046, #1054 and #1060.** The diff here includes their commits until they merge.

## In short

With the pull requests this follows, a hatch can be picked, turned and lined up with something. It can't simply be nudged.

With this change it can. Pick a floor's, a region's or a wall's hatch with Tab, then use Move, the arrow keys or a drag. The whole hatch shifts and the floor or the wall stays where it is, in plans, sections and elevations alike.

A hatch that is locked to something stays locked if it moves along that line. Moved off it, it lets go, and the status bar says what it no longer follows.

![Siding in an elevation, and moved up so a course meets the window sills](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/hatch-all-views/move.png)

*Siding in an elevation, and moved up so a course meets the window sills*

## What changed

- `move_pattern {id, by, view?}`: a new command beside `rotate_pattern` and `align_pattern`.
- Move, the arrow keys and a drag use it while a pattern is picked. In a section or an elevation a drag that starts on that wall no longer draws a selection box, and it shows where the lines will land.
- The message on unlocking names the level or the grid ("Level 2", "Grid 1"), not its id.
- Move's length in sections and elevations is written on a light ground, so it reads over the selected wall.

## Tests

The full suites were run on the last pull request of this series, which holds this one: 4,953 engine tests and 3,127 window tests pass, and so do the integration, command line and translation tests. One window test fails for want of a real graphics card, as it does on main. This branch's own Clippy and translation checks are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9me4LLseAj4NhdbJh
