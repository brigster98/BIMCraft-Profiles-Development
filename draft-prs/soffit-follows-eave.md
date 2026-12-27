<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A soffit is the board that closes the underside of a roof's overhang. Today a new one is placed with its underside at the eave, so the board itself sits inside the roof, and when the roof is raised afterwards the soffit stays behind at its old height.

With this change the board starts just under the eave, where it is nailed on site, and goes up and down with that eave when the roof or its level moves. A soffit whose height you typed yourself stays where you put it.

It also saves a few clicks and a surprise: the tool starts on picking roof edges when the project has a roof, and says so when the finished soffit is outside the plan's view range, instead of seeming to have made nothing.

Draft: the long test suites are still running on this branch.

## What changes

- **Starting height.** Without a height given, `soffit` puts the top of its board at the underside of the first eave picked. Its thickness is measured plumb, so a sloped soffit is right too. In the window the height follows the soffit type and the slope chosen while sketching.
- **Following.** A soffit hung under an eave moves up and down with it when the roof is raised or lowered, or when the level the roof stands on moves. Undo takes both back together.
- **Starting the tool.** With a roof in the project the sketch starts on Pick Roof Edges. Started in a 3D view or a section, the tool says to open a plan and leaves no tool on.
- **After Finish.** When the plan doesn't show the new soffit because it is over the plan's cut, a note says to look in the 3D view.
- Properties shows the soffit icon for a selected soffit.

Projects saved before open as they were: no soffit moves on opening, and the file format is unchanged.

## Tests

- 26 engine tests and 20 window tests on soffits pass, new ones among them for the height under a flat and a sloped soffit, for following a raised roof and a moved level, and for undo.
- Tried by hand in the window on a house in feet and inches.
- Format, lint (Rust 1.100) and the translation check are clean.
- The full suites are still running; this line is updated when they finish.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6JpRtPC9m8KFNZD6k
