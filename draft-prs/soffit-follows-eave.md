<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A soffit is the board that closes the underside of a roof's overhang. Today a new one is placed with its underside at the eave, so the board itself sits inside the roof, and when the roof is raised afterwards the soffit stays behind at its old height.

With this change the board starts just under the eave, where it is nailed on site, and goes up and down with that eave when the roof or its level moves. It keeps its distance under the eave, also when you typed its height yourself.

It also saves a few clicks and a surprise: the tool starts on picking roof edges when the project has a roof, and says so when the finished soffit is outside the plan's view range, instead of seeming to have made nothing.

## What changes

- **Starting height.** Without a height given, `soffit` puts the top of its board at the underside of the first eave picked. Its thickness is measured plumb, so a sloped soffit is right too. In the window the height follows the soffit type and the slope chosen while sketching.
- **Following.** A soffit moves up and down with its eave, by as much, whatever its height under it, when the roof is raised or lowered, or when the level the roof stands on moves. Undo takes both back together.
- **Starting the tool.** With a roof in the project the sketch starts on Pick Roof Edges. Started in a 3D view or a section, the tool says to open a plan and leaves no tool on.
- **After Finish.** When the plan doesn't show the new soffit because it is over the plan's cut, a note says to look in the 3D view.
- Properties shows the soffit icon for a selected soffit.

Projects saved before open as they were: no soffit moves on opening, and the file format is unchanged.

## Tests

- 27 engine tests and 20 window tests on soffits pass, new ones among them for the height under a flat and a sloped soffit, for following a raised roof and a moved level, and for undo.
- Tried by hand in the window on a house in feet and inches.
- Format, lint (Rust 1.100) and the translation check are clean.
- Full suites, before #1202 was merged: 6,066 engine tests and 3,867 window tests pass. One window test fails, the section box caps on a graphics card, which fails on this machine without the change too. The bad-input sweep was run on the ten commands this touches (soffit, roof, roof_by_face, level, level_type, type, delete_type, rename_type, move, offset) and passes.
- `crates/ui-rune` passes clippy with the change (checked before that merge).
- Run again after merging main with #1202: 710 engine tests around soffits, roofs, fascias, gutters, levels and sections and 498 window tests around sketching and roofs pass; format, lint and the translation check are clean.
- The CI passed on every other Linux and Windows job at 51a377ec, run in our fork; the core on Windows was cut off at its 2 hour limit after its main suite had passed (6,501 tests): [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52397603469).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6JpRtPC9m8KFNZD6k
