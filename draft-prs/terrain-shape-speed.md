<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Modify Sub Elements nearly freezes on a toposolid made from a CAD survey. Every time the window draws, BIMCraft searches the whole ground again to find what the cursor is over and what each height label should say.

After this PR it works that out once and keeps it until the ground changes. On a made-up survey of 8,594 points, a frame in the 3D view goes from 3.2 seconds to about 10 ms.

## What was slow

- In 3D, finding the point or edge under the cursor searched every point for both ends of every fold line, each frame.
- Each height label searched every plane of the ground, each frame. #1129's limit of 300 labels in view hides most of this, and that limit stays.
- The Convert Lines button worked out every fold line each frame, even with no edge picked.

## What it changes

- `view3d::ShapePicks` holds the handles, edges and folds of one ground. The window keeps it in the shape cache with the marks and drops it when the ground is edited.
- The labels of a frame share one lookup of the ground's heights.
- Convert Lines looks at the folds only when an edge is picked.

## Measured

Time per frame in Modify Sub Elements, on Linux with software drawing, on a made-up survey of 8,594 points:

| View | Before | After | Every label drawn, before | After |
|---|---|---|---|---|
| Plan | 114 ms | 85 ms | 13.6 s | 113 ms |
| 3D | 3,234 ms | 9.8 ms | didn't finish | 40 ms |

"Every label drawn" is with the 300-label limit switched off, to time the labels alone.

## Tests

- New: picks on a made-up survey match a search of every point, and the kept marks and picks are worked out again after an edit.
- The tests around shape editing and ground pass: 325 for the window and 367 for the engine. Clippy is clean.
- The CI passed on every other Linux and Windows job at 6d8956a4, run in our fork; the core on Windows was cut off at its 2 hour limit after its main suite had passed (6,499 tests): [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52357776359). Before main at cd72e63d was merged in, every Linux and Windows job passed, that one included, at 3171ead9: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52159615116). Not tried on a real graphics card.

## Limits

- The plan of a ground this large takes about 90 ms a frame even in plain Modify. That is a separate, known problem in the plan's drawing, and this PR doesn't touch it.
- Redrawing the 3D view after an edit on that survey still takes about half a second.
- Add Point and Add Split Line still search the whole ground for a point to snap to at each move of the cursor. This wasn't timed; the same kept picks could serve them in a later change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF61tC1LeTFQsNRqGqg
