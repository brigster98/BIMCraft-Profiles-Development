<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

Built and working. The full test suites pass, and so does the sweep of bad input over every command. It also carries #1122's one commit, so the checks can run.

**Depends on #1089 (keynotes on the drawing).** The diff here includes its commits, and those under it, until they merge. Its own change is the commits "A keynote legend lists the notes tagged on its sheet" and after.

## In short

A keynote legend lists every note in the project, on every sheet. A sheet with three notes on it still carries the whole list.

With this, one legend can stand on every sheet and list only the notes tagged there. Schedules already do this for doors and windows on a sheet's plans. This gives legends the same choice.

![One legend on two sheets](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/keynotes/legend-by-sheet.png)

## What it does

- A legend's Filter tab has three choices: Everything, The notes on its sheet, and The notes in these views.
- The tag decides, not the element. A wall that shows on a sheet with no keynote on it isn't listed.
- Sections, elevations and details count as well as plans. Other schedules still take plans only, because a section sees through the building.
- A tag that is hidden, outside the crop, or whose element is hidden in the view isn't listed.
- A sheet with no notes on it says so on screen. Nothing extra prints.
- New legends still start on Everything.
- Commands: the same `visible_in` that schedules have.

## Speed

The notes in use are found once for a state of the project, and every sheet that holds the legend reads the same list. Panning and zooming find nothing again.

## Tests

- New: each sheet lists its own notes; crop and hiding; plain labels and tags with the number among other words; naming a section; what a legend counts as shown is what the drawing letters, for a plan and a section; ten sheets find the notes once.
- Related tests: 67 in the window and the engine's keynote, classification and schedule tests pass.
- Full suites, run on #1119 and #1120 merged together: the engine's 5,088 tests and its 432 in separate files pass, and the window's pass but one, a graphics card test that needs a real card.
- The sweep of bad input over every command passed in the checks here.
- Both of those ran before the last merge, which brought #1122's lint fix and four fixes to the schedule grid's keys. After it Clippy 1.101 is clean, and the 118 window tests of keynotes, tags and the schedule grid pass.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
