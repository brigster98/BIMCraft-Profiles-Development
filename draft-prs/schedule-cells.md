<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1109, and through it on #1096 and #1059.** The diff here includes their commits until they merge. It also carries #1122's one commit, so the checks can run.

## In short

Today a schedule on screen can only be read: to change a door's mark you select the door and find the field in Properties. With this, you type in the schedule's own cells, as in a spreadsheet: fill down, copy, paste, clear and replace all.

What you type goes where the value belongs. A mark is the door's own; a width is the door type's, and the window says how many doors change with it. A cell that is worked out from the model can't be typed in and says why.

This is dansity's work, brought together with ours as dansity suggested, so that everything on schedules is in one place. dansity's commits are here under their own name.

## What it takes in

- #1066: typing in the grid, and the `schedule_edit` command behind it. All of one paste or fill is one undo step.

## How it fits with ours

- A key table's pick is chosen from the table's rows, in the table's order. A key the table doesn't have is refused, with the keys there are.
- What a picked row says can't be typed over in the schedule: it is the table's, and the cell says so.
- A door's or a window's level is typed, and its sill counts from that level.
- Comments and marks are typed in every category, and in a schedule of several categories too. The first one typed makes its parameter, so a new project's Comments column can be filled at once.

## Tests

Run on the last pull request of the row, which holds this one and all the others: the engine's tests, the window's, the whole-program tests and clippy. What failed at first is fixed or corrected here and was run again. A few small fixes to undo, find and Tab in the grid came after that run; the window's schedule, key and undo tests pass with them, and the checks here run everything on the final commits. One window test fails on the software graphics card used, with or without this change (`the_card_draws_a_section_box_s_caps…`).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
