<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1159**, which stands on #1154. The diff here includes their commits until they merge.

## In short

A schedule today is one flat list with one total at the end. A door schedule by floor can't say "Level 1" over its doors or total each floor, and one with 200 rows runs off the bottom of the sheet.

With this, each sort field can have a heading over its group and a line of totals under it. A long schedule stands in blocks side by side, and what doesn't fit goes on on the next sheet, by itself, as rows come and go. Columns can share a heading ("Size" over Width and Height), and a schedule can be duplicated.

![Doors grouped by level, with a heading and totals for each, and Size over Width and Height](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-on-the-sheet/groups.png)

![The same schedule on a sheet, in two blocks side by side](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-on-the-sheet/split.png)

## What changes

- **Groups.** `sort` takes `header`, `footer` and `count` for each field (up to four), and `grand_total: false` leaves out the row at the end. In Schedule Properties they are ticks under each sort field. They show in the grid, on sheets and in CSV, Excel and ODS files, and in the workbook that is edited in Excel and read back, where nothing is read from them. Area Summary's group totals are these now: one mechanism for areas and everything else, so the command's reply lists them in `groups`, not as rows named in `footers`.
- **Split.** `place` and `modify` take `split: {height, blocks, gap}`, in Properties when a schedule on a sheet is picked. `continues` carries the rows left over on, on the same sheet or another, as many as it has room for; the reply's `rows_left` counts them. Rows on no sheet are said under the schedule, on screen only, where a click continues them on a sheet you pick, and in the notes of `render` and `export`.
- **Shared headings.** A field's `over`, or a column's menu, Heading Above.
- **Duplicate.** `duplicate_view` takes a schedule; right click one in the browser.

## How it works

Headings and totals are kept beside a table's rows, never among them, so typing in cells, checks and comparisons read the same rows as before. They are made and kept with the table: an edit makes again only the rows it reaches. Only a split's settings are stored; which rows a block holds is worked out as the sheet is drawn.

FORMAT is 43: a build without split schedules would print the whole schedule on every sheet it goes on to, and couldn't open a file with two parts on one sheet. 41 and 42 are taken by #1156 and #1174. An older file opens as it is. Every file this build saves is format 43, with a split schedule or without, so an older build refuses all of them as newer: worth knowing when trying it beside another build.

A graphic schedule shows drawings, not rows, so it isn't split.

A block never ends on a group's heading or starts on its totals. A continuation that nothing is left for prints nothing, and the window says so.

## Not in this one

- A group that runs on into the next block doesn't repeat its heading there.

## Tests

`crates/core/tests/schedule_groups.rs`, `crates/core/tests/schedule_split.rs`, the sheet's layout in `sheet.rs`, and the window's clicks in `schedgroups.rs`. On this branch merged with main of 27 December (e81377e0): Clippy 1.101 on the whole workspace, format and the translation check are clean; the engine's 6,396 tests, its 604 in `crates/core/tests` and 548 of the window's schedule, sheet, area, filter and table tests pass. The long bad-input sweep is left to the checks here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
