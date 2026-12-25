<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A family can draw symbols in plan today, such as a door's swing, but nothing in elevation. So a window can't show which way it opens and a flush door can't show its panels, unless someone models thin solids to look like lines.

With this PR a symbolic line or arc can be drawn on an upright plane of its family. Elevations and sections then draw it, on every window or door of that family, sized by the same formulas and switched by the same parameters as the rest of it.

It stays notation: 3D views, plans, IFC and quantities never have it.

**Draft: the long test runs are still going. Still to come here or right after: drawing these lines by clicking in the elevation, and dashed opening lines.**

![An elevation: two casements, a panelled door and an awning window, their opening lines and panels drawn by their families](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-elevation-lines/elevation.png)

![The Family Editor's Front elevation with a symbolic line picked, its Work Plane and Seen From in Properties](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-elevation-lines/elevation-line-light.png)

## How it works

- A symbol's `line` or `arc` takes a `host`, a reference plane or a reference line's face, in place of Ref. Level. Its points are in that plane's own axes. Without a `host` nothing changes, and it is written as before.
- `seen_from` is `both` (the default, for a window), `front` or `back`: a cabinet's back shows no doors.
- A view draws the lines until it sees their plane nearly edge on (85 degrees), so an angled bay's side windows keep theirs.
- Its own element never hides a line, and whatever stands in front does. The line is moved toward the eye just past the solids over it, no farther, so an appliance standing in a corner cabinet's notch still hides the panels behind it.
- Visible, subcategory (Windows > Opening can be hidden in a view), colour, detail levels, flips and nested families work as they do in plan.
- Family Editor: Annotate > Symbolic Line in an elevation makes one on that view's work plane. Properties has Work Plane and Seen From rows. The elevations pick it by a click or a box, snap to it and drag it.
- A family may hold 256 symbols, up from 64, as many as it may hold forms.
- The file format stays 22, which no release has yet, with a note by `FORMAT`.

## Speed

A shape's lines, and how far they move for a way of looking, are kept with the shape's other derived results. Windows of one type are worked out once and an edit elsewhere makes none again. A 3D view has none to draw, so turning the camera costs nothing more. The elevation above took 34 ms with the lines and 31 ms without (unoptimised build).

## Not in this PR

- An arc or a line is placed by its numbers and then dragged; drawing it by clicks builds on #939's line tool.
- Text, dots and fills stay in plan.
- The lines are solid. Dashes at paper size are next.

## Tests

- New: 10 engine tests (`family_elevation_tests.rs`) and 4 in the window (`tests/family_elevation_lines.rs`).
- FULL SUITES: running; counts to follow.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8cYqWH8RSHTqRC8QS
