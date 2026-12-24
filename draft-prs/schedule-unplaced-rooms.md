<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1113, and through it on #1109, #1096 and #1059.** The diff here includes their commits until they merge. It also carries #1122's one commit, so the checks can run.

## In short

Today a room exists only once there are walls to put it in. With this, a building's programme can be written in the room schedule first: a number, a name, a type and whatever else the project keeps, for rooms that have no place yet.

When the walls are there, you pick the room from the list and click where it goes. It is the same room, so nothing typed for it is lost. A room can also be taken off its plan and kept in the schedule.

This is dansity's work, brought together with ours as dansity suggested, so that everything on schedules is in one place. dansity's commits are here under their own name.

## What it takes in

- #1090: the `room_add` and `room_unplace` commands, `room` with `place`, the Placed field and the room schedule's Rooms menu.

## How it fits with ours

- Rooms not placed yet show in the ready-made room schedules, with no level and no area rather than zero.
- A schedule that lists only what its sheet's plans show leaves them out there.

## Tests

Run on the last pull request of the row, which holds this one and all the others: the engine's tests, the window's, the whole-program tests and clippy. What failed at first is fixed or corrected here and was run again. A few small fixes to undo, find and Tab in the grid came after that run; the window's schedule, key and undo tests pass with them, and the checks here run everything on the final commits. One window test fails on the software graphics card used, with or without this change (`the_card_draws_a_section_box_s_caps…`).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
