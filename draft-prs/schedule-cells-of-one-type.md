<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Some cells of a schedule belong to a type: a door's Width is its type's, so changing it in one row changes every door of that type. Type a value the type can't have into several such rows at once, and it is refused, but only the first row was told. The others read as changed, and they weren't.

Now every row that was refused says so, with the same reason.

## What changes

- `schedule_edit`, pasting or filling several cells, and importing a workbook list each refused cell under `refused`.
- Cells that are accepted, and two cells of one type that disagree, behave as before.

## Tests

- Two doors of one type given a width of 200 m: both are refused with one reason, and another cell in the same edit is still written.
- On this branch merged with main of 27 December (e81377e0): Clippy 1.101 on the whole workspace, format, the catalogs, all 17 tests of typing in cells and 30 other schedule tests pass; the rest is left to the checks.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
