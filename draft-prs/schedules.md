<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1043** (which is on #1042, #1041 and #1010). The diff here includes their commits until they merge. More commits are still coming to this one. The commits after them go one step at a time and can be read in order.

## In short

Schedules are where a project's numbers get checked and printed. Today a formula reads millimeters and square meters whatever units the project uses: in a project in feet, `roundup(Area / 150)` on a 600 square foot room says 1, not 4, without a warning. A schedule can stand on one sheet only, and there is no way to keep a table of your own, such as square feet per person by use, and have rooms read from it.

This makes the numbers follow the project's units, lets one schedule stand on many sheets, and adds Key Tables: a table you type in like a small spreadsheet. A room, a door or a wall type picks a row from a list in Properties, and schedules, formulas and tags read that row's columns.

So an occupant load, a finish schedule or a hardware set is a table, a pick and a formula, with nothing special built in.

## What it adds

- **Formulas know their units.** Each keeps the units it was written in. One from an older file keeps its old meaning, and the `schedule` command's reply warns where that would mislead. `calculate: shown` (the default for new schedules) adds up the numbers as printed; `exact` uses the unrounded ones.
- **One schedule on many sheets**, once on each.
- **Mark and Comments** on more kinds of elements (not yet in planting schedules), and **Level** and **Elevation from Level** for what is placed. A door or window put in on an upper floor of a two-story wall belongs to that floor.
- **Sill Height is always above the door's or window's level**, whatever the wall's base is set to, and moving a wall's base leaves its doors and windows where they stand; one the wall no longer reaches goes onto its base, and comes down with it again. A sill typed under the wall's base is refused, with the lowest the wall takes. `door` and `window` reply with the level and the sill they got.
- A level can be marked as not a story.
- **Only what the plans show.** A schedule can list what the plans on its own sheet show, or what plans you choose show, crop included.
- **Key Tables** (`key_table`, `key_table_import`, `key_table_export`; Manage > Key Tables): typing, Tab, Enter and arrows, copy and paste as tab-separated text, CSV and .xlsx in and out, "Used by" that selects what picks a row. Renaming a row, a column or a table is followed by what names it. Insert from File brings the table along.
- A grouped schedule counts sizes that differ by less than 0.1 mm as one, as an imported model's often do.
- Properties rounds an area once, in the project's units, so it reads the same as the room's label.

## Good to know

- The file format goes from 22 to 25, because an older version would misread these files. Other open PRs use these numbers too, so it may change when this merges.
- Not here: typing in a schedule's own cells, a round trip with a spreadsheet, styling by row, and turned schedules.
- This changes what Sill Height reads where a wall's base is set above or below its level: before, it counted from the wall's base there.
- Coming to this draft: small fixes as they are found.

## Screenshots

| | |
|---|---|
| Key Tables | ![Key Tables, a table typed in like a small spreadsheet](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedules/range-light.png) |
| Dark | ![Key Tables, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedules/window-dark.png) |
| The pick in Properties | ![Picking a row in Properties](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedules/pick-light.png) |

## Tests

On the newest commit:

- Core library tests: 4,912 passed, 18 ignored, none failed. The hostile sweep, on the commit before: all 8 parts passed.
- Core integration tests, on the commit before: 392 passed; on the newest, the schedule and key table ones.
- Desktop, whole suite, two commits before: 3,137 passed, 17 ignored, 2 failed. One was a dormer's window, which the commit after fixes; that test and the roof and sill tests pass on it. The other is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Clippy with Rust 1.100, `cargo fmt --check`, `cargo i18n check`: clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
