<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1114, and through it on #1109, #1096 and #1059.** The diff here includes their commits until they merge. It also carries #1122's one commit, so the checks can run.

## In short

Today a set's column schedule has to be drawn by hand. With this, one is made from the model: the project's columns side by side against its levels, each with its type and its place on the grid, such as `A-1`.

It is a view of its own that goes on a sheet. It is drawn from the columns as they are, so it follows a column that changes.

This is dansity's work, brought together with ours as dansity suggested, so that everything on schedules is in one place. dansity's commits are here under their own name.

## What it takes in

- #1095: the `column_schedule` command, its drawing on sheets, and its tab in the window, made from View > Schedules.

It is the last of dansity's schedule pull requests that are open; nothing in it met ours.

## Tests

Run on the last pull request of the row, which holds this one and all the others: the engine's tests, the window's, the whole-program tests and clippy. What failed at first is fixed or corrected here and was run again. A few small fixes to undo, find and Tab in the grid came after that run; the window's schedule, key and undo tests pass with them, and the checks here run everything on the final commits. One window test fails on the software graphics card used, with or without this change (`the_card_draws_a_section_box_s_caps…`).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
