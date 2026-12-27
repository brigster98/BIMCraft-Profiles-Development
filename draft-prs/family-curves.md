<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A solid in the Family Editor is drawn as an outline of lines and arcs. An oval window, an elliptical arch or a scrolled bracket has to be faked with many small arcs, and those come apart when the family changes size.

With this PR an outline can also have ellipses, parts of ellipses and splines, the same curves detail lines and floor sketches already have. Plan linework can have them too, and they can be dragged, trimmed and extended.

They resize with the family: an oval held to its four planes fills them in every type, an arch widens with its opening and keeps its rise, and a scroll stretches between its ends.

## What it does

- **Spline**, **Spline Through Points**, **Ellipse** and **Partial Ellipse** join the Draw buttons of every form's sketch: extrusions, blends, revolves, sweeps and their voids. Enter or a double click ends a spline; its first point again closes it.
- Profile families take them too, so a crown or a handrail can have a true curve. Convert Lines takes them to symbolic lines and back.
- Align, dimensions and locks reach an ellipse's centre and the four ends of its axes, and a spline's two ends. A spline's inner points take no dimension.
- Part of an ellipse keeps its angles, so half of one keeps its springing points level. A type that asks otherwise is refused, with a message saying why.
- **Handles.** A finished oval, arch or scroll shows handles on the curve: an ellipse at the ends of its axes, a spline at its points. In a sketch, dragging an arch's end widens it and the jamb goes with it.
- **Trim/Extend** works on ellipses and splines, in form sketches, floor sketches and detail lines. Part of an ellipse extends round its ellipse, a spline straight on. A whole ellipse has no end to trim, and the message says so.
- **Line and Symbolic Line** get the same four shapes in their Draw panel, in plans and in elevations. Model Line stays with straight shapes. The curves go into groups and arrays, are snapped to and offset as lines are, and can outline a filled region.
- **Edit Lines** is new: it sketches the selected symbolic lines again, together, with handles and Trim/Extend. A line that isn't moved keeps its formulas.
- The status bar asks for each shape's next point, in the words the project's own line tools use.
- For scripts and agents: `radii`, `angle` and `span`, or `control` and `knots`, or `fit` and its tangents, on a line of a sketch or in a symbol's `curve` in the `family` command. Each number may be a formula. A leg of a sweep's path drawn on a plane of its own takes them as well.
- A sweep along an ellipse or a spline ends square to the curve, as one along an arc does.

The curves are cut into chords where arcs are, more for a finer view, and kept with the family's other solids. Turning the camera builds nothing. Curves the size of a moulding build too. Paint on a small curve or arc now covers all of it: the piece beside a corner could take the paint of the line it met there.

## File format

New fields of format 40, the one main has now. A build of main without this PR refuses a file that has these curves, tried with nine files, one for each place a curve can be. A file without them is unchanged.

## Screenshots

An elliptical arch over its opening:

![An arched opening in 3D](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-curves/arch-3d.png)

A scrolled bracket with a raised oval on its face:

![A scrolled bracket in 3D](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-curves/bracket-3d.png)

Its sketch, dark theme:

![The bracket's sketch, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-curves/bracket-sketch-dark.png)

## Not in this PR

- Curved model lines: they stay straight.
- Align to a curve's points while its sketch is still open: finish the sketch first.

## Tests

Run on Linux:

- Clippy on Rust 1.101 and the catalog check: clean.
- Engine: 6,406 passed, none failed.
- Window: 3,972 passed. One fails there on main too, as that machine has no graphics card: `the_card_draws_a_section_box_s_caps…`.
- The other crates: 757 passed, none failed, and the Rune front end passes its 1,270.
- 23 slow engine tests, among them the sweep of bad input over every command, are left to the checks here.

40 engine tests and 14 window tests are new.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5C9JgAB9X96D5c3NS
