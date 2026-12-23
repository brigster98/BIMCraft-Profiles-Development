<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1009**. The first commits here are that PR's.

## In short

#1009 lets BIMCraft report a building's square footage, but only through commands. Someone at the desktop app can't draw an area line or name an area.

This adds the three tools: Area Plan, Area Line and Area. One click lays lines round the outside of the building. You then type a name, click inside a loop, and the plan shows its square footage.

It also makes mistakes easy to see. A gap in an outline is marked where it is broken, and floor that nobody has counted is shaded while an area tool is in use.

![Pick Walls: the blue strip shows where the area line will go](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/area-plans-desktop/ribbon-light-2-pick-walls.png)

*Pick Walls: the blue strip shows where the area line will go*

![Deleting a line between two areas asks which one stays](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/area-plans-desktop/ribbon-dark-7-which.png)

*Deleting a line between two areas asks which one stays*

## What it adds

- **Area Plan** asks for a level and an area set, and opens the plan or makes it, with lines round the exterior walls unless that is unticked.
- **Area Line** draws with every shape of the Draw panel. **Pick Walls** shows a blue strip where the line will go; Space turns it to the wall's other side, and Tab takes the walls joined to it. **All Exterior Walls** lays the outline, or brings it back to walls that moved.
- **Area** takes a new name or one used before. The loop under the pointer fills and shows its square footage before the click.
- **Area Types** changes a set's types, colours and total groups.
- **Editing**: Trim, Split, Offset and Fillet work on area lines as on detail lines. Space flips a selected line that came from a wall. An area's label can be dragged without the area leaving its loop. Deleting a line between two areas asks which one stays.
- **`area_check`** is a new command that lists what is wrong on a level, changing nothing: open areas and their gaps, two areas in one loop, empty loops inside the building, lines off their walls, and the areas whose number is out of date because of it.
- **A moved wall no longer leaves an old number unnoticed.** The command that moved it says so. The area plan and any schedule of areas show which numbers are old, with an **Update Area Lines** button that brings them up to date in one step.
- **Area Summary** is under View > Schedules, so the square footage table is one click away.

The marks and the shading are on screen only and never print. The write-up is `docs/areas/area-plans.md`; the code is `crates/core/src/areas/look.rs` and `crates/ui-egui/src/areas.rs`.

## Worth a look

- **`ribbon.rs` is shared.** In a narrow window the area tools move into their panel's list before any other panel gives way, so the rest of the Architecture tab stays as it is on `main`. On an area plan it is the other way round: Area Line and Area stay and the others fold.
- **A stair opening is shaded too** while an area tool is in use, because an empty loop is also what a forgotten corner looks like.
- **An area can remember where its label was put.** That is one optional key in the file. The file format number stays the one #1009 sets.

## Tests

New tests: `crates/core/tests/area_tools.rs` (17) and `crates/ui-egui/src/tests/areas.rs` (31).

Core library: 4,889 passed, plus the hostile-parameters sweep in all 8 parts. Core integration: 367 passed. Desktop: 3,141 passed, 1 failed. The failure is `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails the same way on `main` on our machine, which has no graphics card. Clippy on Rust 1.100 and formatting are clean.

## Not in this PR

- Lines that follow their walls by themselves, with no button to press. That is being built and will be added to this draft.
- A word at print or export while a number is old. The marks are on screen only.
- Tidying one leftover: if a line is flipped, then deleted, and All Exterior Walls is taken again, a short joining line stays behind. No total changes.
- A styled area tag, colour legends, and areas in IFC.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7YYTN3Q2q5boa6e18
