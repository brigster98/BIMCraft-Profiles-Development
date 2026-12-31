<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1336 and #1345.** The diff here includes their commits until they merge.

## In short

You could place one truss at a time. With this PR two clicks lay the whole row: click both ends of one truss, and the rest stand at their spacing down the walls it stands on.

Each one takes its shape from the roof right where it stands. Under a hip they get lower toward the end by themselves, and when the roof changes they all follow it.

One callout says what the row is, such as (15) T1 TRUSSES @ 24" O.C. The count is read from the row, so it stays right when the spacing or the roof changes.

## What it does

- **Lay Out** on the Options Bar: Along the Walls (what it starts with), At a Spacing (a third click says how far) or One Truss. The spacing starts at 24" or 600 mm, and the row shows before the last click. The last truss stands at the end of the row, so its gap can be smaller than the spacing but never larger.
- **Properties** has the number of trusses, the spacing and the length of the row. All of it can be changed later.
- **Framing Callout** takes a row of trusses as it takes joists. Its count leaves out places where the roof has no room for a truss, and a note on the row names those.
- **Split Off This Truss** and **Split Where the Shape Changes**, on the right-click menu, part a row, for a girder or a gable truss of its own type. One undo puts it back.
- **Schedules** have a line for each different shape with how many there are, and the cut list counts them the same way.
- **IFC** gets each truss as an assembly of its own, whose GlobalId stays the same from one export to the next.
- **Commands**: `truss` takes `run` (a length, or `"walls"`) and `spacing`, and `truss_split` parts a row.

A row is one element, so it moves, copies, turns and mirrors as one. Trusses of one shape are worked out once. After an edit only those whose stretch of roof changed are worked out again, and turning the camera rebuilds nothing.

The file format goes to 78.

## Not in this PR

Girders that carry other trusses, hangers, and trusses that lap over a hip end. The callout and the split are what those will build on.

How it works is in [structure and MEP](docs/areas/structure-and-mep.md#trusses).

## Tests

Rows along walls and to a given length on either side, gable and hip roofs, shapes shared and kept after an edit, places with no room, split by number and by shape, copied, turned and mirrored, the callout, the schedule, refused values and IFC. In the window: laying a row, the preview, typing the spacing and splitting from the menu.

Every Linux and Windows job passed in [a full run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Ftruss-layout) of this commit in our fork.

## Pictures

Before the second click, the whole row shows with how many there are:

![A plan of a gable house with 22 trusses previewed along its walls](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/truss-runs/preview.png)

The row laid and called out:

![The same plan with the trusses dashed and one callout across them](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/truss-runs/callout.png)

Under a hip roof (hidden here) each truss has the height its place gives it:

![A 3D view of a house with trusses that get lower toward the end wall](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/truss-runs/hip.png)

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8zfbu1qapduRA8Wed
