<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1154, and through it on #1145 and the schedule pull requests under it.** The diff here includes their commits until they merge; only the last commit is new.

## In short

The schedule grid already zooms with Ctrl and the wheel, but only while the pointer is over a row, and the row you point at slides away as it zooms, so in a long schedule you lose your place.

Now it zooms from anywhere over the schedule, the headings and the empty space beside a short table included, and the cell under the pointer stays under it. Wheeling over another palette no longer zooms the schedule.

## What changes

- Ctrl with the wheel, or a pinch, zooms from 50 to 300 % anywhere over the grid. Zoom to Fit (Ctrl+0) still puts it back to 100 %.
- The row and the column under the pointer stay where they are, as far as the table can scroll. Headings and frozen columns stay at their edges.
- Before, a schedule with the keyboard also zoomed when the wheel turned over Properties or the Project Browser. It no longer does.
- Nothing is saved in the project and no command changes. The rows are not made again on zooming, only drawn.

## Tests

- A new window test turns a real wheel with Ctrl held over a row, the headings, the empty space and Properties, and checks the zoom and that the row under the pointer stayed there.
- Clippy on 1.101 and the translation check are clean. The whole window suite: 3,183 pass and 1 fails, `the_card_draws_a_section_box_s_caps…`, which also fails on main on that machine, as it has no graphics card.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
