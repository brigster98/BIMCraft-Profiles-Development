<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1096, and through it on #1059.** The diff here includes their commits until they merge.

## In short

Today a schedule on screen is a plain list, and any edit of the model works the whole table out again. With this, a schedule opens as a grid like a spreadsheet's: headings and first columns stay in place while the rest scrolls, columns are resized, moved, sorted, totalled and renamed at their headings, and cells are picked in ranges.

After an edit, only the rows that edit touched are made again, so big schedules stay quick.

This is dansity's work, brought together with ours as dansity suggested, so that everything on schedules is in one place. dansity's commits are here under their own name.

## What it takes in

- #1051: a schedule's rows are kept between edits.
- #1053: the grid on screen.

Both now also work with what #1059 and #1096 add: key tables, formulas in the project's units, totals of the numbers shown, a schedule that lists only what its sheet's plans show, and the ready-made schedules. What only plans show is left out after the rows are made, so changing a view or its crop makes no row again.

## What comes next

Each as a pull request of its own, on this one:

- typing, filling and pasting in cells (#1066)
- Excel files written and read back (#1069)
- checks, and comparing a schedule with an earlier one (#1075)
- the keynote list (#1078)
- rooms that are not placed yet (#1090) and the graphical column schedule (#1095)

## Not done yet

- It compiles, but its tests haven't run yet. New tests for the two parts together are being written.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
