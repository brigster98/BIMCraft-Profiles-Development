<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1059** (which is on #1043, #1042, #1041 and #1010). The diff here includes their commits until they merge; this one's own are the last. It also carries #1122's one commit, so the checks can run.

## In short

A new schedule starts empty today: pick a category, then choose each column, the sorting and the totals, and first make any parameter the project doesn't have, such as a fire rating or a floor finish.

This puts four finished schedules at the top of New Schedule: doors, windows, room finishes and room areas. Picking one shows its columns and what it will add to the project. OK makes it.

What you get is an ordinary schedule in the project's own units, to change as you like.

![New Schedule with the four ready-made schedules at the top](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/ready-made-schedules/finishes.png)

## What it adds

- **New Schedule** lists Door Schedule, Window Schedule, Room Finish Schedule and Room Areas over the categories, with "In project" beside one that is there. A pick shows its name, what it is for, its headings, and the parameters it adds. A double click makes it.
- **Doors:** mark, size, type, operation, fire rating, hardware set, comments. **Windows:** a row for each size, counted, with its head height. **Room finishes:** floor, base, wall, ceiling. **Room areas:** by level, added up.
- **The project's own come first.** The Door and Window Schedules every project has are filled while nobody has changed them; after that they are left alone and a "Door Schedule 2" is made. A parameter the project has by that name is used as it is, and never made another kind: where it can't be, the column is left out and a line over the schedule says so until it is dismissed.
- **Commands:** `schedule {template: "door_schedule" | "window_schedule" | "room_finish_schedule" | "room_areas"}`, beside the templates there are, and `schedule {templates: true}`, which lists them all. One undo step.

## Good to know

- No file format change.
- Nothing new is worked out while a view is drawn or turned. A schedule's table is kept as before, and the window works out a pick once.
- The parameters it makes (Fire Rating, Hardware Set, and the four finishes) have the same GUID in every project and are named in the project's language, so an English and a Portuguese project agree on them.
- It also fixes Insert from File: a file with a changed Door Schedule was refused by a project that had changed its own. It now comes in beside it, numbered.
- A door family's own Fire Rating stays its doors'; the other doors have the project's, in the same column.
- A column that had to be left out can be added later: once its parameter allows it, the note over the schedule has an Add Column button, which puts it in its place and changes nothing else.
- The notes over a schedule are in English for now, in every language of the window.
- Not here: the rooms on each side of a door, subtotals by level, and typing in a schedule's cells.

## Tests

- The whole desktop suite: 3,146 passed. One failed, `the_card_draws_a_section_box_s_caps...`, which fails the same way on main on a machine with no graphics card.
- The whole core library suite: 4,912 passed, none failed. It ran on the commit before the newest, which changes only what `schedule` does with `fields` given beside a `template`; that has its own tests.
- Integration tests of every crate: 462 passed.
- The sweep of bad input over every command, on the same commit as the core suite: all 8 parts passed.
- This change's own tests (`tests/ready_made.rs` in the core and in the desktop): 13 and 8 passed. They cover feet and metric output, three languages, an insert between two projects, one undo step, and parameters already there by another kind.
- Clippy with Rust 1.100, `cargo fmt --check`, `cargo i18n check`: clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
