<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1154.** The diff here includes its commits until it merges; what is new here is the zoom, in `schedgrid.rs`.

## In short

The schedule grid already zooms with Ctrl and the wheel, but only while the pointer is over a row, and the row you point at slides away as it zooms, so in a long schedule you lose your place.

Now it zooms from anywhere over the schedule, the headings and the empty space beside a short table included, and the cell under the pointer stays under it. Wheeling over another palette no longer zooms the schedule.

## What changes

- Ctrl with the wheel, or a pinch, zooms from 50 to 300 % anywhere over the grid. Zoom to Fit (Ctrl+0) still puts it back to 100 %.
- The row and the column under the pointer stay where they are, as far as the table can scroll. Headings and frozen columns stay at their edges.
- Before, a schedule with the keyboard also zoomed when the wheel turned over Properties or the Project Browser. It no longer does.
- Nothing is saved in the project and no command changes. The rows are not made again on zooming, only drawn.

## Tests

- The full CI passed on every Linux and Windows job at 3efe4baa, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52144795968). It shows red because its two macOS jobs never started, for want of a machine.
- A new window test turns a real wheel with Ctrl held over a row, the headings, the empty space and Properties, and checks the zoom and that the row under the pointer stayed there.
- On this branch merged with main of 27 December (e81377e0): Clippy on 1.101 and the translation check are clean. The window's schedule, filter and sheet tests pass with it, on the branch of the schedules on the sheet, which holds this one. Before that merge the whole window suite passed but for `the_card_draws_a_section_box_s_caps…`, which also fails on main on that machine, as it has no graphics card.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
