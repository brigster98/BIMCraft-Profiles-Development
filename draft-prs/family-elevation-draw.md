<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #939 and #1125.** Both are merged in here; only the commits after them are new.

## In short

#1125 lets a family show lines in elevation, such as a door's panels or a window's opening lines, but each one has to be placed by typing its numbers.

With this PR they are drawn: open the family's Front elevation, choose Symbolic Line, and click a rectangle for each panel. It is the same line tool #939 gives the plan, with the same shapes, snaps and preview.

A new Model Line button on Create does the same for model lines, which the engine already had but the window could not make.

**Draft: it waits for #939 and #1125.**

![The Front elevation of a door family, its last panel being drawn with Symbolic Line](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-elevation-draw/symbolic.png)

![Model Line in the same elevation: the leaf's outline, and the line's rows in Properties](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-elevation-draw/model.png)

## How it works

- Symbolic Line in an elevation draws on the view's work plane, or on the centre plane it looks at when the work plane is seen edge on. Drawn from the back, the lines land where they were clicked.
- Create > Model Line has the straight shapes (line, rectangle, polygons, Pick Lines), in the plan and the elevations. A click or a box picks a model line; a drag moves it along its plane, Ctrl and a drag copies it, Delete removes it. Properties shows its Work Plane, Length and Subcategory.
- An elevation keeps showing the family while a tool draws in it. Before, only the plan did. It also holds still while lines are drawn past the family's edge, so a chain joins and stays under the pointer.
- The line tool and the others (Align, Measure, Move and the rest) put each other down.
- No change to the engine's commands or the file format beyond #1125's.

## Not in this PR

- Rotate, Mirror, Scale and the clipboard don't take a model line yet: each says so, and that Filter takes it out of the selection. It has no pin, which would need a change to the file. {3D} draws one without picking it.
- Text, dots and fills stay in plan.

## Tests

- New window tests: a symbolic line drawn from all four sides, and where the work plane is edge on; model lines drawn, picked, dragged, copied and deleted, and the drawing staying in sight while the tool is on.
- Engine: 4,954 pass, and 313 in the separate test files. Window: 3,190 pass. One graphics card test (a section box's caps) fails on the software driver of the machine used. The runs also found 13 translations lost in merging the two branches; they are back, and the two tests that caught it pass again. Clippy 1.101 is clean, and Clippy and fmt are clean in Rune's front end too, which names the new kind of selection.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8cYqWH8RSHTqRC8QS
