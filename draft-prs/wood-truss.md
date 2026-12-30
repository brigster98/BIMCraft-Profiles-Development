<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Draft: it works, and [the full tests](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fwood-trusses) are running in our fork._

## In short

BIMCraft can frame a roof with rafters, but there is no truss. This PR adds the first one: click one wall, then the other, and a wood truss stands between them with its top right under the roof. Change the roof and the truss changes with it.

It is the ground for a **truss template in the Family Editor**, which comes next. The roof gives a truss its outline, and a truss family will say how its webs go. Until then four common layouts are built in, and they turn into four ready-made families that anyone can open and change.

It decides nothing about steel, and it is for drawing and scheduling only. No loads, plates or design values are in it: the engineer and the truss's maker design it.

## What it does

- **Truss** on the Structure tab, in the Framing panel: two clicks in a plan. The truss itself shows before the second click, on the walls' outside faces and bearing on their tops. The `truss` command does the same.
- **Four layouts, standing in for the families**: king post, Fink, Howe and Pratt. The type has the layout, the longest panel, and a section each for the top chords, the bottom chord and the webs (size, material, species, grade).
- **It follows the roof**: ridges off the middle, single slopes, flats and gambrels all work. Overhangs run to the roof's edge unless you give them, and an end on an inside wall has none. With no roof it is a plain gable of the height you give.
- **An edit is never refused because a truss no longer fits.** The truss draws what it can and says what is wrong, in Properties and in the command's reply.
- **Plies**, for a girder of several side by side.
- **Drawings**: each ply in plan at its real width (a line with a tick at each bearing at coarse and medium detail), and its pieces in 3D and sections. It can be scheduled, with its span, heights, heels and overhangs, and has a cut list.
- **IFC**: an `IfcElementAssembly` `TRUSS` with an `IfcMember` for each piece.

What is worked out is kept until the truss, its roof or its type changes, so turning the camera rebuilds nothing.

The file format goes to 76, for the new element and its types. Files from before open as they are.

## Not in this PR

The truss template and its families (next: only `truss/layout.rs`'s rules give way to them, and files made before keep their trusses), trusses laid across a roof at a spacing with one callout, steel, which waits for a design of steel construction as a whole, scissor, attic and gable-end trusses, and trusses carried by other trusses. A truss can't be tagged yet and its mark isn't written on the plan (the callout comes with laying them out), it can't be in a group, and one taken off a roof whose slopes differ becomes an even gable of the same height. This is the first step of the roadmap's "Automatic roof structure" row.

How it works is in [structure and MEP](docs/areas/structure-and-mep.md#trusses).

## Tests

New tests cover the outline under each roof shape (gables, hips and their peaks, single slopes, flats, gambrels, a truss along a ridge), the four layouts, plies, bearing on walls, overhangs, copies and roof edits, plans at each detail level, sections, 3D, schedules, IFC, saving and reading, and refused values, plus the tool, Properties and Edit Type in the window. These pass, as do the related existing tests of the engine and the window.

**Still running: the long full test suites.** This stays a draft until they pass.

## Pictures

A section through a made-up house, its trusses selected:

![A section with a Fink truss under a gable roof](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wood-truss/section.png)

The same trusses in 3D, with the roof hidden:

![Five trusses standing on the walls](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wood-truss/3d.png)

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8zfbu1qapduRA8Wed
