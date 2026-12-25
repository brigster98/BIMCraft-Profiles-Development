<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1030**. It also carries #1122's one commit, so the checks can run.

## In short

A sweep in the Family Editor pushes a shape along a path: a moulding round a cabinet, a nosing round a countertop. Today that path is drawn by hand on one flat plane, so it can't turn down a corner, and when the cabinet changes size the path stays where it was drawn.

With this PR you point at the edges instead. The path runs along them, over any faces, and goes with them when the form changes size.

A swept blend, which changes from one shape to another along its path, can now take each of its two shapes from a profile family, as a sweep can since #1030.

## What it does

- **Pick Edges** on the Sweep and Swept Blend tabs opens in 3D. The edge under the pointer lights up, a click adds it, a second click lets it go. Tab takes the whole edge of a face, then of the other face. Reference lines can be picked too, which lays a path out over several planes.
- **Other Face** stands the profile on the other of the two faces that meet at the first edge. The profile's outline is shown there as soon as an edge is picked.
- Corners are mitred in space. The profile is carried from the first edge without twisting, so it may end up turned off the faces further on, as a moulding that starts on a wall does up a rake. The Options Bar and the family's check say by how much, and the status bar says when Other Face lays it flat all the way.
- A form can be followed while its Visible is off, so a hidden guide solid can carry mouldings.
- **Edit Profile 1** and **Edit Profile 2** of a swept blend each have a list, Flip and Load Profile. Two sizes of one profile are paired line to line, so their corners run straight.
- A form that a sweep follows can't be deleted from under it; the message says which sweep.
- For scripts and agents: `sweep.path`, `sweep.on_face` and `sweep.end_family` in the `family` command. A path's legs may also be lines and arcs drawn on planes of their own.

The edges and the path are worked out once per change. Moving the pointer or turning the camera only reads them.

## File format

New fields of format 22, which hasn't been released. A build that already reads 22 but not these fields lists them as left out, and would show a swept blend with a second profile family as a plain sweep.

## Screenshots

Tab takes the whole edge of a face at once:

![Pick Edges with the top's four edges lit](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-sweep-paths/path-edges-1-tab-light.png?v=2)

A board along an eave and up the gable, mitred where it turns:

![The finished sweep on a gabled form](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-sweep-paths/path-edges-8-gable-made-light.png?v=2)

A swept blend along an edge, from one size of a profile family to another, dark theme:

![A swept blend with a profile family at each end](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-sweep-paths/path-edges-5-blend-dark.png?v=2)

## Not in this PR

- The rim a void cuts, such as a sunk panel's: only a form's own edges have names that hold from size to size. It is refused with that reason.
- Drawing a path's own lines on several planes in the window. The engine takes them.
- A raking profile, worked out to meet a level one on a slope.

## Tests

Run on Linux at e3353804:

- Clippy on Rust 1.101 and the catalog check: clean.
- Engine: 4,904 passed, none failed. `hostile_params_never_panic_or_break_the_model` was stopped after 40 minutes without a failure, still moving; the sweeps job here runs it in four parts.
- Window: 3,133 passed, 2 failed. `the_card_draws_a_section_box_s_caps…` fails on that machine on main too, as it has no graphics card. `an_edit_on_the_card_is_a_patch…` is timed and slipped on a busy machine; it passes alone.
- The other crates pass, and the Rune front end builds.

15 engine tests and 9 window tests are new.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9f98yUeRY7Zq2UecR
