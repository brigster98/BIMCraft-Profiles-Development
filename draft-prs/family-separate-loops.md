<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A family can hold an extrusion drawn as several separate shapes, such as the four legs of a table. In plan, BIMCraft drew one outline round all of them, so stray lines ran from shape to shape. A hole in a shape wasn't drawn at all.

With this change a plan draws each shape where it lies, with its holes, and nothing between them. The 3D view already had them right.

Fixes #1140.

![Before (top) and after (bottom): three shapes in one extrusion, one with a hole](https://raw.githubusercontent.com/brigster98/bimcraft-profiles-development/e9bfddba5038d673b91ddb2c3cc0a781a4ea5d46/family-loops/plan-before-after.png)

## How

- `Family::extruded` makes one piece for each region of the sketch, and each piece on a level plane keeps its own outline and holes. Before, several regions shared the hull of all their points, and a single region's holes were dropped.
- A void's regions stay one solid, since they cut as one.
- The project's plan and the Family Editor's both draw from these pieces, so both are fixed.

## Not in this change

- A revolve of several outlines still takes one outline round them all in plan.
- While a sketch is being drawn, snapping still uses the outline round all the shapes.

## Tests

- Two new tests, both failing without the fix: separate shapes with nothing drawn between them, and a hole with what shows through it.
- The engine's 4,891 tests and its 45 integration files pass, and so does the every-command sweep. Of the window's tests, 3,109 pass; the section box caps test for the graphics card fails on the software driver used here, with and without this change. Clippy (Rust 1.101), formatting and the translation check are clean.
- These ran before #1122's lint commit was merged in; clippy, formatting and the translation check ran after.

It also carries #1122's one commit, so the checks can run.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF63MVn1KDMUUFxGtuX
