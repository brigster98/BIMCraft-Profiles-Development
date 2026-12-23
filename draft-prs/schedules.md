<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1043** (which is on #1042, #1041 and #1010). The diff here includes their commits until they merge. More commits are still coming to this one. The commits after them go one step at a time and can be read in order.

## In short

Schedules are where a project's numbers get checked and printed. Today a formula reads millimeters and square meters whatever units the project uses: in a project in feet, `roundup(Area / 150)` on a 600 square foot room says 1, not 4, without a warning. A schedule can stand on one sheet only, and there is no way to keep a table of your own, such as square feet per person by use, and have rooms read from it.

This makes the numbers follow the project's units, lets one schedule stand on many sheets, and adds Key Tables: a table you type in like a small spreadsheet. A room, a door or a wall type picks a row from a list in Properties, and schedules, formulas and tags read that row's columns.

So an occupant load, a finish schedule or a hardware set is a table, a pick and a formula, with nothing special built in.

## What it adds

- **Formulas know their units.** Each keeps the units it was written in. One from an older file keeps its old meaning, and `info` warns where that would mislead. `calculate: shown` (the default for new schedules) adds up the numbers as printed; `exact` uses the unrounded ones.
- **One schedule on many sheets**, once on each.
- **Mark and Comments** on more kinds of elements (not yet in planting schedules), and **Level** and **Elevation from Level** for what is placed. A door or window put in on an upper floor of a two-story wall belongs to that floor. A level can be marked as not a story.
- **Only what the plans show.** A schedule can list what the plans on its own sheet show, or what plans you choose show, crop included.
- **Key Tables** (`key_table`, `key_table_import`, `key_table_export`; Manage > Key Tables): typing, Tab, Enter and arrows, copy and paste as tab-separated text, CSV and .xlsx in and out, "Used by" that selects what picks a row. Renaming a row, a column or a table is followed by what names it. Insert from File brings the table along.
- Properties rounds an area once, in the project's units, so it reads the same as the room's label.

## Good to know

- The file format goes from 22 to 25, because an older version would misread these files. 23 and 24 are left for two other branches of ours (#1009 is 23). The number has to rise in the order things merge, so it may change before this does.
- Not here: typing in a schedule's own cells, a round trip with a spreadsheet, styling by row, and turned schedules.
- Coming to this draft: a door's or window's sill always measured from its level, and two small fixes for Insert from File when both projects have a table of the same name.

## Screenshots

| | |
|---|---|
| Key Tables | ![Key Tables, a table typed in like a small spreadsheet](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedules/range-light.png) |
| Dark | ![Key Tables, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedules/window-dark.png) |
| The pick in Properties | ![Picking a row in Properties](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedules/pick-light.png) |

## Tests

- Desktop, whole suite: 3,138 passed, 17 ignored, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Clippy with Rust 1.100, `cargo fmt --check`, `cargo i18n check`.
- Core library tests: running on this code, 3,786 of about 4,930 passed so far and none failed.
- The hostile sweep: 5 of 8 parts passed on an earlier commit of this branch; it is still to be run on this one.

These ran before the last commit, which only takes in #1043's newest test corrections.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
