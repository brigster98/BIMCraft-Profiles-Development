<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

You can already model a dormer from ordinary walls and an ordinary roof. What you can't do is open the main roof under it: only the built-in one-click dormer makes a hole, and that hole never moves again.

This adds **Dormer Cut**, under the Dormer button. Click the main roof, the dormer's roof, then each side of the hole. The side of a wall you click is where the main roof stops, inside or outside. The hole shows before anything is cut.

The cut remembers what it was made from. Move a wall, change a pitch or slide the whole dormer, and the hole follows. If the dormer breaks through the eave, click the eave too, and the roof, its fascia and its gutter stop on each side.

![A dormer of ordinary walls and an ordinary roof, before the cut and after it, through the eave](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dormer-cut/before-after.png)

![Picking the sides of the hole in a plan](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dormer-cut/plan-picks-light.png)

![The gutter stops on each side of the notch, and the downspout stands at the nearer end](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dormer-cut/wall-dormer-gutter.png)

## What changed

- `dormer_cut {roof, dormer, walls, edges?}` makes the cut, a new kind of element. Each wall has its own face (finish or core) and offset.
- The hole is the part of the main roof under the dormer's roof, up to the lines where the two roofs meet, inside the walls picked. It goes plumb through the roof.
- In the window the tool works in a plan and in the 3D view, and picks carry over from one to the other. A strip lights what a click would take. Enter, **Finish** or a click on empty space cuts the roof; if a side is still open it lights red and the message says what to click. **Finish** and **Cancel** stand in the ribbon, as they do for a sketch.
- A cut is picked in the 3D view by its outline, or from its roofs and walls. Properties lists each wall with its face and offset, and **Edit Dormer Cut** goes back to the picks.
- A gutter that meets the notch is closed by an end cap on each side, and a downspout that hung there moves to the nearer end.
- Flipping one of the dormer's walls keeps the hole on the side you picked. The two roofs picked the wrong way round, a wall the hole doesn't reach and the same cut made twice are refused.
- Copying or mirroring a dormer brings a cut of its own. Deleting the cut closes the roof. An edit that would leave a cut nothing to cut, or open a side that was closed, is refused, and the message says which cut and why.
- The hole reaches everything that reads a roof's openings: 3D, sections, rafters, areas, volumes and IFC.
- A wall whose top is attached to a roof that runs into another roof no longer stands up through that other roof past the join.
- The zoom buttons on a view no longer count as a click on the view under them, with any tool.

## Good to know

- The hole is worked out once when something it is made of changes, and kept. Turning the camera or editing elsewhere never works it out again, and a test holds that.
- The file format goes to 44, because an older version can't read a file that holds a cut; it says the file is newer. (41, 42 and 43 are used by #1156, #1174 and #1205.) Older files open as before.
- A plan breaks the eave where a wall dormer cuts through it. It draws no hole inside a roof, as it draws no roof opening.
- A cut can't be put in a group. Deleting a cheek wall opens that side of the hole, and a wall dormer moved up the roof keeps its notch out to the eave.

## Tests

- 24 tests of the cut in the engine and 9 in the window, by clicks in a plan and the 3D view. They pass, and Clippy is clean.
- After merging main with #1202: 2,472 engine tests (dormers, roofs, framing, sketches, IFC, file formats and what is near them) and 347 window tests (dormers, roofs, sketches, the canvas) pass, none fail, and Clippy is clean.
- The full suites ran before that merge (engine 6,086, its separate test files 581, window 3,872, the rest 755). One window test failed, `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which failed on main before this branch too, on the same machine.
- The sweep of bad input over every command (`hostile_params_never_panic_or_break_the_model`) is too slow to finish on that machine, but passed in this pull request's own checks before that merge. There, Linux and Core without LAZ lost their machines partway, with no test named; the rest passed.
- The full CI passed on every Linux and Windows job at 8c130404, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52188440942). It doesn't show green because its macOS jobs were cancelled, for want of a machine.
- An IFC export with a cut opens in IfcOpenShell without a message, the roof short by exactly the hole.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9WhsndsTGFt1nYg3d
