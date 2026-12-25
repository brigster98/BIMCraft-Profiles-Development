<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1030**. It also carries #1122's one commit, so the checks can run, and #1016's one commit, without which the 3D view of a brand new family can stop answering.

## In short

A sweep in the Family Editor pushes a shape along a path: a moulding round a cabinet, a nosing round a countertop. Today that path is drawn by hand on one flat plane, so it can't turn down a corner, and when the cabinet changes size the path stays where it was drawn.

With this PR you point at the edges instead. The path runs along them, over any faces, and goes with them when the form changes size.

A swept blend, which changes from one shape to another along its path, can now take each of its two shapes from a profile family, as a sweep can since #1030. Its path can turn corners too, where before it was one line or one arc.

## What it does

- **Pick Edges** on the Sweep and Swept Blend tabs opens in 3D. The edge under the pointer lights up, a click adds it, a second click lets it go. Tab takes the whole edge of a face, then of the other face. Reference lines can be picked too, which lays a path out over several planes; they are drawn in 3D while Pick Edges is on.
- **Other Face** stands the profile on the other of the two faces that meet at the first edge. The profile's outline is shown there as soon as an edge is picked, and stays as it stood when the first edge is let go.
- Corners are mitred in space. The profile is carried from the first edge without twisting, so it may end up turned off the faces further on, as a moulding that starts on a wall does up a rake. The Options Bar and the family's check say by how much, and the status bar says when Other Face lays it flat all the way.
- A form can be followed while its Visible is off, so a hidden guide solid can carry mouldings.
- **Edit Profile 1** and **Edit Profile 2** of a swept blend each have a list, Flip and Load Profile. Two sizes of one profile are paired line to line, so their corners run straight.
- A swept blend's path can be several lines, arcs or edges. The shape changes evenly along the whole length and is mitred at each corner, at the size it has there. Each profile stays at the end it was given. A closed path is refused, since it has no ends for two profiles.
- In plan a sweep or swept blend shows the strip it covers, whichever face its profile stands on and also where its path climbs.
- A form that a sweep follows can't be deleted from under it; the message says which sweep.
- For scripts and agents: `sweep.path`, `sweep.on_face` and `sweep.end_family` in the `family` command. A path's legs may also be lines and arcs drawn on planes of their own.

The edges and the path are worked out once per change. Moving the pointer or turning the camera only reads them.

## File format

New fields of format 22, which hasn't been released. A build that already reads 22 but not these fields lists them as left out, and would show a swept blend with a second profile family as a plain sweep. It refuses a swept blend whose path has several lines.

## Screenshots

Tab takes the whole edge of a face at once:

![Pick Edges with the top's four edges lit](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-sweep-paths/path-edges-1-tab-light.png?v=2)

A board along an eave and up the gable, mitred where it turns:

![The finished sweep on a gabled form](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-sweep-paths/path-edges-8-gable-made-light.png?v=2)

A swept blend along an edge, from one size of a profile family to another, dark theme:

![A swept blend with a profile family at each end](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-sweep-paths/path-edges-5-blend-dark.png?v=2)

And round two corners, small at one end and large at the other:

![A swept blend mitred at two corners](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-sweep-paths/path-edges-11-blend-corners-made-light.png)

## Not in this PR

- The rim a void cuts, such as a sunk panel's: only a form's own edges have names that hold from size to size. It is refused with that reason.
- Drawing a path's own lines on several planes in the window. The engine takes them.
- A raking profile, worked out to meet a level one on a slope.

## Tests

Run on Linux at 61f24b02:

- Clippy on Rust 1.101 and the catalog check: clean.
- Engine: 4,899 passed, none failed. The 8 slowest (the bad-input sweep, the random-edit oracles and a tower) were left to the checks here.
- Window: 3,137 passed, 1 failed, two commits earlier; the 667 family tests again at the tip, all passing. `the_card_draws_a_section_box_s_caps…` fails on that machine on main too, as it has no graphics card.
- The engine's and the command line's integration tests pass. The Rune front end's own 1,227 tests and Clippy pass at 5903b323, which changes only one of those tests.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9f98yUeRY7Zq2UecR
