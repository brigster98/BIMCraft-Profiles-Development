<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Place a plan on a sheet and lay out the notes and titles around it. Then draw one wall past the plan's edge, and the whole plan slides sideways on the paper, because a view stands on its sheet by the middle of its frame and the frame just grew on one side.

With this, what is already drawn stays exactly where it was on the paper, whatever is drawn, moved, cropped or deleted in the view. Only the frame grows, on the side where something was added.

Edits stay as fast as they were without sheets.

## What changes

- After each command the engine moves a viewport by as much as its frame's middle moved, the other way, in the same Undo step (`sheet::keep_still`). It did this for level heads already; now it does it for plans, sections, elevations, details and drafting views, whatever moved the frame.
- The title still hangs from the frame's lower left corner, so it makes way for what is drawn there.
- A viewport the command itself placed, moved, turned or rescaled is left where that put it.
- A viewport moved only this way doesn't count as a change to its sheet for the revisions.

## How it stays fast

Asking a view what it shows takes the whole model. So the box each placed view is framed by is kept, and carried through an edit that can't have moved it (`sheet/kept.rs`): everything the edit changed, before and after, lies inside the box and still reaches each edge it reached. Only the other views are asked again. A kind of element it doesn't know has the uncropped views asked, which is slower but never wrong.

Moving a wall in a tower of 120,000 elements took 44 ms with eleven plans on sheets and 44 ms with none (measured before main's last merge).

A cropped section or elevation is framed by its crop alone, as #1161 made it, so it asks nothing of the model.

## Tests

- `tests/view_still.rs`: what is drawn keeps its place on the paper as walls are drawn past the edge and crops dragged, in plans, sections and drafting views, turned ones too.
- `tests/view_boxes.rs`: every box carried on is held to one asked afresh, after a long row of edits, and an edit inside a building asks no view.
- The core's own tests round sheets, sections, views, revisions and schedules pass on main cd72e63d (785 of them; one slow picture test of sections had not finished). Format, Clippy 1.100 and the translation check are clean.

There is no new command, no file format change and no new wording in the interface.

The full CI passed on every Linux and Windows job on the new main (#1279) at 6933bcd6, #1249's last commit, which holds all of this one, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52490796456). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF689y6VN7dBSCYaiEh
