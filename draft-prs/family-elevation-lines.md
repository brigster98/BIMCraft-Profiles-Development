<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A family can draw symbols in plan today, such as a door's swing, but nothing in elevation. So a window can't show which way it opens and a flush door can't show its panels, unless someone models thin solids to look like lines.

With this PR a symbolic line or arc can be drawn on an upright plane of its family. Elevations and sections then draw it, on every window or door of that family, sized by the same formulas and switched by the same parameters as the rest of it.

It stays notation: 3D views, plans, IFC and quantities never have it.

**Draft: the engine and window suites pass. Drawing these lines by clicking in the elevation is #1133, on top of #939's line tool.**

It also carries #1122's one commit, so the checks can run.

![An elevation: two casements, a panelled door and an awning window, their dashed opening lines and their panels drawn by their families](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-elevation-lines/elevation.png?v=2)

![The Family Editor's Front elevation with a symbolic line picked, its Work Plane and Seen From in Properties](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-elevation-lines/elevation-line-light.png)

## How it works

- A symbol's `line` or `arc` takes a `host`, a reference plane or a reference line's face, in place of Ref. Level. Its points are in that plane's own axes. Without a `host` nothing changes, and it is written as before.
- `seen_from` is `both` (the default, for a window), `front` or `back`: a cabinet's back shows no doors. The editor names the two by the views that show them (Front view, Back view), and a level plane has no sides.
- A view draws the lines until it sees their plane nearly edge on (85 degrees), so an angled bay's side windows keep theirs.
- Its own element never hides a line, and whatever stands in front does. The line is moved toward the eye just past the solids over it, no farther, so an appliance standing in a corner cabinet's notch still hides the panels behind it. It is moved in runs, each past what is over that run alone, so on an angled bay a sill nose under one end of an opening line doesn't bring the other end out over the wall.
- `style`, one of the project's line styles, gives a line its colour and its dashes, as long on paper at any zoom and running on round a panel's corners.
- Visible, subcategory (Windows > Opening can be hidden in a view), colour, detail levels, flips and nested families work as they do in plan.
- Family Editor: Annotate > Symbolic Line in an elevation makes one on that view's work plane. Properties has Work Plane and Seen From rows. The elevations pick it by a click or a box, snap to it and drag it.
- A family may hold 256 symbols, up from 64, as many as it may hold forms.
- The file format stays 22, which no release has yet, with a note by `FORMAT`.

## Speed

A shape's lines, and how far they move for a way of looking, are kept with the shape's other derived results. Windows of one type are worked out once and an edit elsewhere makes none again. A 3D view has none to draw, so turning the camera costs nothing more. The elevation above took 34 ms with the lines and 31 ms without (unoptimised build).

## Not in this PR

- An arc or a line is placed by its numbers and then dragged; drawing it by clicks is #1133.
- Text, dots and fills stay in plan.
- A line is one pixel wide in the picture, as an elevation's other lines are; its style's pen doesn't thicken it.

## Tests

- New: 15 engine tests (`family_elevation_tests.rs`, and one in `family/elevation.rs`) and 5 in the window (`tests/family_elevation_lines.rs`).
- Engine: 4,903 pass, and 322 in the separate test files. Window: 3,113 pass. One graphics card test (a section box's caps) fails on the software driver of the machine used, which has no graphics card.
- After those runs, one of the new window tests was corrected and two types were given names for the lint; all 704 window tests of families pass with those. The last commit, a small fix for a line under more than 128 faces, came later: its own test passes, and the checks here run everything on it. Clippy 1.101, formatting and translation catalogs are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8cYqWH8RSHTqRC8QS
