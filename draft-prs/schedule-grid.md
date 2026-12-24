<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1096, and through it on #1059.** The diff here includes their commits until they merge. It also carries #1122's one commit, so the checks can run.

## In short

Today a schedule on screen is a plain list, and any edit of the model works the whole table out again. With this, a schedule opens as a grid like a spreadsheet's: headings and first columns stay in place while the rest scrolls, columns are resized, moved, sorted, totalled and renamed at their headings, and cells are picked in ranges.

After an edit, only the rows that edit touched are made again, so big schedules stay quick.

This is dansity's work, brought together with ours as dansity suggested, so that everything on schedules is in one place. dansity's commits are here under their own name.

## What it takes in

- #1051: a schedule's rows are kept between edits.
- #1053: the grid on screen.

Both now also work with what #1059 and #1096 add: key tables, formulas in the project's units, totals of the numbers shown, a schedule that lists only what its sheet's plans show, and the ready-made schedules. What only plans show is left out after the rows are made, so changing a view or its crop makes no row again.

## What comes next

Each is a pull request of its own, on this one:

- typing, filling and pasting in cells (#1110, from #1066)
- Excel files written and read back (#1111, from #1069)
- checks, and comparing a schedule with an earlier one (#1112, from #1075)
- the keynote list (#1113, from #1078)
- rooms that are not placed yet (#1114, from #1090) and the graphical column schedule (#1116, from #1095)

## Tests

Run on the last pull request of the row, which holds this one and all the others: the engine's tests, the window's, the whole-program tests and clippy. What failed at first is fixed or corrected here and was run again. A few small fixes to undo, find and Tab in the grid came after that run; the window's schedule, key and undo tests pass with them, and the checks here run everything on the final commits. One window test fails on the software graphics card used, with or without this change (`the_card_draws_a_section_box_s_caps…`).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
