<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1122** (its one commit is here so the checks can run).

**Draft again:** what is here is finished and its checks pass. Editing these curves is being added: handles to drag, Trim/Extend, and using them in linework.

## In short

A solid in the Family Editor is drawn as an outline of lines and arcs. An oval window, an elliptical arch or a scrolled bracket has to be faked with many small arcs, and those come apart when the family changes size.

With this PR an outline can also have ellipses, parts of ellipses and splines, the same curves detail lines and floor sketches already have.

They resize with the family: an oval held to its four planes fills them in every type, an arch widens with its opening and keeps its rise, and a scroll stretches between its ends.

## What it does

- **Spline**, **Spline Through Points**, **Ellipse** and **Partial Ellipse** join the Draw buttons of every form's sketch: extrusions, blends, revolves, sweeps and their voids. Enter or a double click ends a spline; its first point again closes it.
- Profile families take them too, so a crown or a handrail can have a true curve.
- Align, dimensions and locks reach an ellipse's centre and the four ends of its axes, and a spline's two ends. A spline's inner points take no dimension.
- Part of an ellipse keeps its angles, so half of one keeps its springing points level. A type that asks otherwise is refused, with a message saying why.
- For scripts and agents: `radii`, `angle` and `span`, or `control` and `knots`, or `fit` and its tangents, on a line of a sketch in the `family` command. Each number may be a formula.

The curves are cut into chords where arcs are, more for a finer view, and kept with the family's other solids. Turning the camera builds nothing. Curves the size of a moulding build too, and so do arcs under about 5 mm in radius, which a sketch used to refuse.

## File format

New fields of format 22, which hasn't been released. A file without these curves is unchanged.

## Screenshots

An elliptical arch over its opening:

![An arched opening in 3D](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-curves/arch-3d.png)

A scrolled bracket with a raised oval on its face:

![A scrolled bracket in 3D](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-curves/bracket-3d.png)

Its sketch, dark theme:

![The bracket's sketch, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-curves/bracket-sketch-dark.png)

## Not in this PR

- Handles on the curve itself.
- Align to a curve's points while its sketch is still open: finish the sketch first.
- Trim/Extend to Corner on an ellipse or a spline.

## Tests

Run on Linux:

- Clippy on Rust 1.101 and the catalog check: clean.
- Engine: 4,910 passed, none failed.
- Window: 3,113 passed. One fails there on main too, as that machine has no graphics card: `the_card_draws_a_section_box_s_caps…`.
- The other crates: 737 passed, none failed, and the Rune front end builds.
- The sweep of bad input over every command is left to the checks here.

21 engine tests and 4 window tests are new.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5C9JgAB9X96D5c3NS
