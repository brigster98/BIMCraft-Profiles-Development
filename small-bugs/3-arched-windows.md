<!-- title: Cut every arched window in a long wall (fixes #810) -->
## In short

A wall with a few arched windows shows them arched. Add more windows to the same wall and, past some number, every opening in it turns into a plain rectangle, though the windows themselves are still arched.

With this PR each opening keeps its own shape however many the wall holds.

Fixes #810.

![Eight arched windows in one wall. Above: before. Below: with this PR.](https://raw.githubusercontent.com/brigster98/bimcraft-profiles-development/pr-assets/small-bugs/arched-windows.png)

Eight arched windows in one wall. Above: before. Below: with this PR.

## The cause

Cutting shapes out of a wall has a limit on how much work one wall may take, so a hostile file can't hang the app. Each opening was cut out of the whole wall, and each cut left more faces for the next one to go through, so the work grew much faster than the number of windows. Past the limit the wall falls back to rectangles.

## What it changes

- A straight wall is first cut across halfway between neighbouring openings (`walls::between_voids`), so each opening only meets its own stretch of wall. The limit itself is unchanged.
- The same for slanted walls.
- A paragraph in `docs/areas/families.md`.

## Tests

`a_long_wall_of_many_arched_windows_is_cut_in_the_shape_of_each`: 16 windows with stepped arched openings in a wall of five layers, written first and seen failing.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF63MVn1KDMUUFxGtuX
