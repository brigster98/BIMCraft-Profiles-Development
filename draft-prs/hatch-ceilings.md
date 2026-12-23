<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1046, #1054, #1060 and #1071.** The diff here includes their commits until they merge.

## In short

A ceiling's tiles always run through the middle of the room, level. When the last row at the wall is a sliver, there is no way to shift the grid.

With this change the tiles behave like any hatch. In a ceiling plan, line a joint up with a wall, a grid or another edge, nudge the grid, or turn it. Click the padlock and it follows that edge when it moves.

A ceiling nobody touches looks as it does today, and the 3D view's tiles lie as the plan's do.

![A ceiling's tiles as they start, moved to whole tiles along two walls, and turned](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/hatch-all-views/ceilings.png)

*A ceiling's tiles as they start, moved to whole tiles along two walls, and turned*

## What changed

- A ceiling holds `pattern_origin`, `pattern_angle` and `pattern_lock`, as a floor does. `pattern_origin: null` puts the tiles back through the middle.
- `align_pattern`, `rotate_pattern` and `move_pattern` take a ceiling. So do Tab, Move, Rotate, Align and Delete in a ceiling plan.
- Rotate on a ceiling starts at its middle.
- **What changes in existing files:** where a tiled ceiling's material also has a surface pattern, that pattern now starts where the tiles do. Before, it started at the project's zero.

## Tests

The full suites were run on the last pull request of this series, which holds this one: 4,953 engine tests and 3,127 window tests pass, and so do the integration, command line and translation tests. One window test fails for want of a real graphics card, as it does on main. This branch's own Clippy and translation checks are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9me4LLseAj4NhdbJh
