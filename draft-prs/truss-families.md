<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1336.** The diff here includes its commits until it merges.

## In short

A truss takes its outline from the roof, but its webs came from four layouts written in the code. With this PR anyone can draw their own: **New Family > Trusses** opens a sample truss in the Family Editor, and you draw the webs on it from chord to chord.

A web's ends are kept as shares of the truss, so a web drawn at half the slope stays at half on every truss, whatever its span or pitch. Webs can also be drawn in one panel and repeated, so a longer truss gets more of them.

King Post, Fink, Howe and Pratt are now ordinary families that you can open, change and copy. Under any roof with a peak they lay the same webs as before.

## What it does

- **Web** draws lines between the chords. An end near a quarter, a third, a half, or another web's end takes it. Drag an end along its chord, or type where it goes in Properties, as a number or a formula.
- **In Every Panel** makes a web repeat: you draw it in one panel, which is shaded, and it is laid in every panel of the truss. The copies show thin and dashed.
- **Family Types** has the sample truss's Span, Peak, Height and Panel. Change them to see the webs on another truss.
- **Truss Type Properties** picks the truss family and has **Edit Family**. The type still has the size, material, species and grade of each part, and the longest panel.
- **Commands**: `family` takes `webs` for a family of category `truss`, and `type` takes `family` and `family_type` in place of `layout`.

A web that doesn't fit a truss is left out of it, and the truss has a note that says so. Nothing a roof does can make a truss fail.

The webs are read when a truss is worked out, which is kept until the truss, its roof, its type or its family changes. Turning the camera rebuilds nothing.

The file format goes to 77. A truss type from a file of 76 takes the ready-made family of its layout, and the project is given all four. One thing differs: where a roof has no single peak (a level top, a hip end), a Fink or a King Post used to be laid as a Howe. Now the family is laid as drawn, by where the top is highest, and a note says that a family with repeating webs suits it better.

## Left open on purpose

A truss family gives the webs only. A family that draws the whole truss, chords included, and is stretched to fit is another way to do it. Which one steel needs is still to be settled, so in the engine what depends on the answer is kept to `family/truss.rs` (what a family says) and `truss/layout.rs` (how it is laid). The editor's side, the `webs` parameter and what files save would follow it too. A family with chords of its own would most likely add them beside `webs`, so files made now would still open.

Scissor and attic trusses, whose bottom chord isn't one straight line, and trusses laid across a roof at a spacing (#1366) are not in this PR.

How it works is in [families](docs/areas/families.md#truss-families) and [structure and MEP](docs/areas/structure-and-mep.md#trusses).

## Tests

The four old layouts are laid beside the four families on many outlines and must agree wherever the roof has a peak. Others cover a family of one's own, refused values, files of format 76, and in the window drawing, dragging, typing, repeating, loading and editing.

Every Linux and Windows job passed in [a full run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52894334496) of this commit in our fork.

## Pictures

A Fink truss open in the Family Editor, one web selected:

![Four webs between the chords of a sample truss](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/truss-families/webs.png)

A Howe truss: three webs drawn in the shaded panel, and where they repeat, dashed:

![A shaded panel with its webs, and the same webs dashed in the next panel](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/truss-families/repeating.png)

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8zfbu1qapduRA8Wed
