<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1248** (views stay still on the paper). The diff here includes its commits until it merges.

## In short

Today, changing something you see on a sheet means leaving the sheet: a double click opens the view in its own tab, you fix the wall or the note there, and come back to see how it looks on the page.

With this, a double click goes into the view right where it stands on the sheet. Every tool works there as in the view's own tab, and the rest of the sheet stays around it, faded, so you see the page while you work. A schedule's cells can be typed in on the sheet too.

A double click outside the view, or Finish Editing View, brings you back to the sheet.

![A plan edited where it stands on its sheet, a wall selected in it](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/edit-on-sheet/dark-ribbon-3-wall.png)

![Typing in a schedule's cell on the sheet](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/edit-on-sheet/dark-ribbon-6-cell.png)

## What works

- Floor plans, sections, elevations, details and drafting views, with every tool. Schedules: picking, typing, copying, pasting and filling cells, split schedules included.
- The view is drawn as it is on paper, at the scale it is placed at. The view control bar shows and changes that scale.
- Zooming and panning move the sheet. The view's own tab keeps its own zoom.
- An edit doesn't wait for the sheet: the faded sheet is drawn again on a worker once the hand has paused.
- What was picked stays picked on coming out. Esc never leaves the view, because one press too many would make the next drag move the viewport.
- Ctrl with a double click, or Open View in Its Own Tab in the right-click menu, opens the tab as before.

## What still opens in a tab

3D views, graphic schedules, and views turned on their sheet. A schedule's fields, sorting and filters are set in its own tab.

## Two fixes that came with it

Both are in main's schedule grid today, in its own tab too:

- Marks typed down a column the schedule is sorted by could go to the wrong rows, since the rows moved between one Enter and the next. They now go to the rows that were under each other when the typing began.
- Letters typed fast right after Enter could be lost.

A placed schedule also keeps its top left corner as it grows, where it grew from its middle before.

## Tests

- `tests/edit_on_sheet.rs` in the window: going in and out, drawing, picking, scales, undo, tabs, the right-click menu and typing in cells. `tests/schedule_on_sheet.rs` in the core: where the cells stand, and the corner that stays.
- On main cd72e63d, 261 window tests round sheets, sections, drafting views, schedules and pictures pass; the one that fails (the graphics card's section box caps) needs a graphics card. The whole window suite passed the same way before that merge (3,985). Format, Clippy 1.100 and the translation check are clean.
- Tried by hand in the real window before main's last merge: plans, sections, elevations and schedule cells. Not tried by hand: a toposolid's points and a railing's hosts while on a sheet, and photo, tick and list cells.

The new wording is in English in every language until it is translated. The file format doesn't change.

The full CI passed on every Linux and Windows job on the new main (#1279) at 6933bcd6, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52490796456). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF689y6VN7dBSCYaiEh
