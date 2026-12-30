<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Draft: it works, and [the full tests](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52668717454) are still running in our fork._

## In short

Two bugs that damage a project without saying so, and a smaller one with the same cause as the second.

- **A project that can't be opened again.** Use Insert from File on a project that has a sheet with a revision ticked on it. The insert works and the project saves, but opening it again is refused: "sheet A101: revision ... isn't in the project's list". Now the revision comes along with its sheet.
- **A locked dimension that moves the wrong wall.** Dimension across a house front, lock the 3000 between two doors, then delete the left door. The end wall jumps and the house is 7 m wide instead of 6 m, with no warning. Now a lock belongs to the two things it was put between, and goes when one of them goes.
- **Typed text on the wrong number.** Words typed over one number of a dimension moved to its neighbour when something was deleted or mirrored. They now stay on their own number.

## How to see them on main

**The insert:**
1. In one project make a sheet and a revision, and tick the revision on the sheet. Save it.
2. In another project draw a wall, then Insert from File the first one. Save.
3. Open what you saved. It is refused.

**The lock:**
1. Draw a front wall 6 m long between two side walls, with two doors in it.
2. Put one dimension across it all: 1000, 3000, 2000. Lock the 3000.
3. Delete the left door. The right side wall moves out by a metre.

The same happened when a wall was moved past the locked pair or added to the dimension before it. Mirroring the walls with their dimension was refused.

## What it changes

- **Insert.** `insert.rs` brought a revision along for a revision cloud and not for the ones ticked on a sheet. `revisions.rs` now brings both the same way. Clouds inside a group type are covered too.
- **The check that let it through.** The check after a command left out a rule that opening a file enforces. It now asks that a sheet's ticked revisions are in the list, so a mistake of this kind is refused at once and not found on reopening.
- **Dimensions.** A lock and a typed text were kept as "the second number" of the string. When the string changed, the second number was another pair. `dims.rs` now carries them over by the two things they stand between, after every command and in copies. A command that would put another wall between a locked pair is refused and says so. When a deletion takes a lock or a typed text with it, the reply's `warning` names the dimension, and the window's note offers to show it, since it may be in a view nobody is looking at. When a deletion leaves an equal dimension with a single number, it stops being equal.

Nothing changes in the file format. The work is done only for dimensions whose references a command changed, so nothing is added to turning or panning a view.

## Not in here

A wall moved towards its locked partner by more than the locked length still leaves the partner on the wrong side of it. That was so before.

## Tests

Eleven new tests: three in `revision_tests.rs` and eight in `dimension_edit_tests.rs`. They cover deleting, moving, adding, mirroring and copying, and saving and opening again. All three bugs were repeated by commands on main (7744d2a3) first, and are gone here.

The full CI on every Linux and Windows job is running in our fork: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52668717454).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8LgbXARRBuVEZXjGp
