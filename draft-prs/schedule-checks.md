<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1111, and through it on #1109, #1096 and #1059.** The diff here includes their commits until they merge. It also carries #1122's one commit, so the checks can run.

## In short

Today nothing tells you that two doors have the same mark, or what changed in the door schedule since the set you sent out. With this, a schedule can check itself: a value that must be there, that nothing else has, that is in a range or on a list, or that a formula holds for. Cells that fail are marked.

You can also keep a schedule as it was under a name, such as an issue's, and see later what changed, what is new and what is gone. The marks show on sheets only if you ask for them.

This is dansity's work, brought together with ours as dansity suggested, so that everything on schedules is in one place. dansity's commits are here under their own name.

## What it takes in

- #1075: the `schedule_check`, `schedule_snapshot` and `schedule_compare` commands, and the grid's Check and Compare menus.

## How it fits with ours

- A check's formula keeps the units it was written in, as a calculated column's does: `Width >= 3` written in feet still means feet after the project changes its units.
- A check that reads a schedule's calculated columns gets the same numbers the schedule shows.
- A check follows a key table's column when it is renamed, and a column that a check reads can't be removed without saying so.
- A schedule that lists only what its sheet's plans show is marked there as the whole schedule is.

## Tests

Run on the last pull request of the row, which holds this one and all the others: the engine's tests, the window's, the whole-program tests and clippy. What failed at first is fixed or corrected here and was run again. A few small fixes to undo, find and Tab in the grid came after that run; the window's schedule, key and undo tests pass with them, and the checks here run everything on the final commits. One window test fails on the software graphics card used, with or without this change (`the_card_draws_a_section_box_s_caps…`).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
