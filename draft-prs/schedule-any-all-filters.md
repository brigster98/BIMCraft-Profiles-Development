<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1145, and through it on the schedule pull requests under it.** The diff here includes their commits until they merge.

## In short

A schedule's filters all have to hold today. "Doors on Level 1" works, and "doors marked D-2 or D-5" can't be asked for, so people make two schedules, or a parameter whose only job is to be filtered on.

A schedule can now list what matches **all** of its filters or **any** of them, and filters can be put in groups: *(mark D-2 or mark D-5) and Level 1*, or *(wide and on Level 1) or marked D-9*.

Schedules made before list the same rows as they did.

![Doors marked D-2 or D-5, on Level 1, with no comment](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-filters/all-with-a-group.png)

![Any of three choices, two of them made of two filters](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-filters/any-with-two-groups.png)

## What it does

- **Filter tab.** With two filters or more, a list above them says "All of these" or "Any of these". Beside each filter is **+ Or** (or **+ And**, where any will do): it puts a second filter with that one, and a frame shows they belong together. The words between the rows always say how they join. The new filter starts as a copy, so no row changes until it is edited.
- **Right click in the grid.** Filter by This Value and Leave Out This Value always narrow what is listed. Where any filter will do, they go with every choice, so the list never grows by it.
- **Command.** `schedule` takes `match: "all" | "any"`, and each filter an optional `group` (1 to 64). Filters of one group count as one and join the other way round, which is enough to write any mix of and and or. `filters: []` also sets the match back to all.
- **Checks, sheets and workbooks** list the same rows as the schedule. Rows are kept between edits as before.

A view's filter still holds every one of its rules, and refuses a group with a message that says so.

## File format

`match` and `group` are written only where they are used. FORMAT stays 25, which no release has yet: an earlier build of 25 leaves them out, says so, and lists what matches every filter. If a release comes with 25 before this does, the number should go up.

## Tests

- The two ways a group joins, for every mix of rows; narrowing; a group left with one filter.
- Through the command: doors by mark, level and width, joined each way; rows after an edit; the file read back; values refused.
- In the window: + Or beside a filter, the list above them, and a cell's filter under "any".

Run here on the final commits: Clippy 1.101 on the whole workspace, the catalogs, the engine's 692 schedule, filter, parameter, steel and command tests, and the new window tests. The whole window suite ran before the last small fixes: 3,182 pass, and one fails on the software graphics card used, with or without this change (`the_card_draws_a_section_box_s_caps…`). The rest of the engine's tests and the bad-input sweep are left to the checks here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
