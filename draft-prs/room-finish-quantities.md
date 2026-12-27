<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1154 (any-or-all filters).** The diff here includes its commits until it merges; this one's own are the last.

## In short

A room finish schedule says what goes on each room's floor, base, walls and ceiling. It doesn't say how much, so someone measures the rooms by hand to order or price it.

This works it out. Every room now knows the area of its walls less the doors and windows, the area of its floor and ceiling, and the length of its base. Two kinds of ready-made schedule use them: one lists every room with its finishes and how much of each, the others list each finish once with its total for the building.

Nothing is typed twice. The finishes are the ones the Room Finish Schedule already has, and the numbers follow the walls.

![Finish quantities for each room, and the totals by finish, on a sheet](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/room-finish-quantities/finish-schedules-sheet.png)

![Finish Totals in New Schedule makes the four totals in one step](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/room-finish-quantities/finish-totals-light.png)

## What it adds

- **Four fields on every room,** read-only: Floor Finish Area, Base Length, Wall Finish Area, Ceiling Finish Area. They can be put in any room schedule, filtered, sorted, totalled and used in formulas.
- **Ready-made schedules** in New Schedule: Room Finish Quantities, and one entry, Finish Totals, with a tick for each of the Floor, Base, Wall and Ceiling Finish Totals. The ticked ones are made in one step.
- **Commands:** `schedule {template: "room_finish_quantities" | "floor_finish_totals" | "base_finish_totals" | "wall_finish_totals" | "ceiling_finish_totals"}`.

## How it measures

- At the walls' finish faces, wherever the project measures its rooms' areas.
- Walls go from the room's bottom to its top, and no higher than the wall itself: under a gable, along an edited outline, up a leaning wall's face. The room's height is a column, so it can be checked.
- A room taller than its walls, such as a living room of two storeys with a wall on each, takes the walls over and under them too, with their own doors and windows. Where two overlap it counts once.
- Doors and windows come off by their width and height, on both sides of a wall two rooms share.
- The base stops at doors, and at windows down to the floor.
- Columns take the finish. Room separation lines and curtain walls take none.
- A room that isn't enclosed, or not placed yet, is blank, not zero.

## Good to know

- No file format change of its own. A project that already has a parameter called Wall Finish Area keeps it, and the field reads that.
- **Nothing is worked out while a view is drawn or turned.** A table is kept until something built changes. An edit now makes again only the rooms on the levels it touched, which speeds up the Area, Perimeter and Volume columns too. After a door is moved in a 20-storey tower with 3,900 rooms, a schedule with Area and Perimeter takes 16 ms (100 ms before), and one with the finish fields 180 ms (1 s when every room was made again).
- A ceiling doesn't cap the walls yet: set the room's Upper Limit and Limit Offset to the ceiling's height.
- Not here: a different finish on each wall of a room, finishes that stop part way up, sloped ceilings, and the floor inside a doorway.

## Tests

- 21 new tests of its own (`crates/core/tests/room_finishes.rs`, `schedule/rows_tests.rs`), each held to sizes worked out by hand.
- 120 random edits, some undone, with the rows kept between them held to the table made whole after each.
- 592 integration tests, the schedule and room tests and 66 schedule tests of the window pass on the merge with main; this pull request's own checks run the rest. Clippy, the formatting and the translation check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5RtYJ52TnhDsgjqVK
