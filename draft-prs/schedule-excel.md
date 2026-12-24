<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1110, and through it on #1109, #1096 and #1059.** The diff here includes their commits until they merge. It also carries #1122's one commit, so the checks can run.

## In short

Today a schedule can be saved as a spreadsheet, but nothing typed there comes back. With this, you export one schedule or all of them, work on them in Excel, and bring the changes back.

Before anything is written you see a list of what changed, and tick what to take. Rows may be sorted and columns moved in Excel: each row still knows which door or room it is. Where the project changed the same cell in the meantime, it is shown as a conflict and the project's value stays unless you say otherwise.

This is dansity's work, brought together with ours as dansity suggested, so that everything on schedules is in one place. dansity's commits are here under their own name.

## What it takes in

- #1069: the `schedule_export` and `schedule_import` commands, the workbook they write, and the grid's Spreadsheet menu. Text files (.csv, .txt) go out and back too.

## How it fits with ours

- A key table's pick is a drop-down of the table's rows in the workbook.
- What a picked row says is locked there, as it is in the window, and typing over it is refused with the reason.

## Tests

Run on the last pull request of the row, which holds this one and all the others: the engine's tests, the window's, the whole-program tests and clippy. What failed at first is fixed or corrected here and was run again. A few small fixes to undo, find and Tab in the grid came after that run; the window's schedule, key and undo tests pass with them, and the checks here run everything on the final commits. One window test fails on the software graphics card used, with or without this change (`the_card_draws_a_section_box_s_caps…`).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
