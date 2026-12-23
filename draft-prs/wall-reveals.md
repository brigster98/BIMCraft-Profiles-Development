<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1033** (any real void in the wall cuts a sweep), which depends on #992. Please take those first. The diff here includes their commits until they land.

## In short

Today a wall can carry trim that stands out from its face (Wall: Sweep), but it can't have a groove cut into it. Panel joints, rustication lines, drips and control joints have to be left out or faked.

This adds Wall: Reveal. Pick a profile, point at a wall, and one click cuts it into the face as a groove. The grooves meet cleanly at corners, break at doors and windows, and show in 3D, sections, elevations and IFC.

It uses the same profile families as sweeps, so there is nothing new to learn or draw. A project with no profile starts with a 3/4" (20 mm) square groove, so the first click works.

![Cutting a groove round a small house](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-reveals/reveal-placing-2.png)

## What it does

- Commands `wall_reveal`, `wall_reveal_set` and `wall_reveal_remove`. A reveal is a part of its wall with an id and a GUID, and follows flip, mirror, split, scale and copy.
- What a profile holds at +x, which a sweep stands out from the face, a reveal presses into the wall.
- Horizontal or vertical. The same reveal on two walls mitres at their corner.
- In the 3D view, sections and elevations a groove lights and is picked ahead of its wall. Delete takes the groove and never the wall; Tab goes on to the wall.
- A run goes on at the last groove's height, and the next one goes at the cursor's height on a wall that already has that groove. Near a groove on another wall it lines up with it, and the label names that wall.
- Started in a plan, the tool says which views it works in and stays in hand when you open one. Properties shows the new reveal while you place it.
- With several walls selected, one click cuts them all. Walls that can't take the groove are left out, and the status bar says which and why.
- A reveal never stops a sweep: trim runs on over a joint.
- A curved wall stays one smooth surface when it is cut. This also holds for one cut only by a window's own shape or a niche, which used to show a line at every strip.

![Grooves on two curved walls, one plain and one layered](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/wall-reveals/reveal-curved.png)

- A wall's cut is kept until the wall or its grooves change, so drawing a view again doesn't cut it again.
- A plan shows vertical grooves at Medium and Fine.
- In IFC each is an `IfcOpeningElement` RECESS voiding its wall.
- Refused in words: a groove as deep as the wall, one clear of it, one that would meet a groove on the other face, one in an opening.

## Limits

- A curved wall takes a limited number of grooves: at least 13 square ones on a 120° arc with a 6 m chord. The next is refused with a message. A straight wall takes 32.
- Slanted and curtain walls don't take reveals.
- Still open: reveals in a wall type, a Walls > Reveals subcategory, and a test with the reveal profile template from #944.
- The two roadmap lines about #728 are removed because that PR is closed. No code from it was used or read.

## Tests

- Engine: 22 tests for reveals (cutting, corners, openings, curved walls, both faces, split, flip, mirror, IFC, plans), and payloads of their own in the rough-input sweep.
- Desktop: 12 tests of the tool by clicks: the first click in an empty project, several walls at once, a wall left out, feet and inches, picking and Delete in the 3D view and in a section, and the height ending with the tool.
- The engine's unit tests pass on this tip (4,928), and so do its integration tests. The rough-input sweep passed in full on an earlier commit of this branch and wasn't rerun here.
- The full desktop suite on this tip: 3,121 passed, 1 failed. The failure is a graphics card test of section box caps, which also fails without this change on the test machine, where graphics are drawn in software.
- Clippy (Rust 1.100.1, the whole workspace), `cargo fmt --check` and `cargo i18n check` are clean on this tip.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8HFxxBDg4UMNsF4hC
