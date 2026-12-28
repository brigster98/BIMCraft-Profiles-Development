<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

The Wall: Sweep tool stays on after a click, so a double click counts as two. Today the second click lays an identical sweep exactly on the first. Nothing on screen shows it, and schedules count the trim twice.

With this PR the second click adds nothing, and a note says that the wall already has this sweep there.

The payoff is that trim lengths in schedules match the trim you see, and one Undo takes a sweep off.

## What it changes

- `wall_sweep` and `wall_sweep_set` refuse a sweep where the wall already has the same one in the same place. The same one means the same profile, type, face, offset, flip and height, or the same place along the wall for a vertical sweep, over some of the same length. The material makes no difference. The place is compared to within 1 mm, the model's tolerance.
- The tool's click goes a little further. A second click lands on the front of the first sweep, so it can be a little off. If the new sweep would lie over the same one, nearer than its profile is tall, nothing is added and the note shows.
- Two runs of one sweep at the same height still fit on a wall when their lengths don't overlap.
- A file that already holds a doubled sweep opens as before. The double can be edited, moved off or removed.

## Tests

- `a_wall_takes_the_same_sweep_in_the_same_place_once`: refused when repeated, when only the material differs, and when one wall of a list has it already. Another height, face, offset or flip is taken.
- `a_sweep_isnt_moved_onto_its_double_but_a_double_from_a_file_can_still_be_edited`
- `wall_sweep_shows_the_sweep_halftone_at_the_cursor_and_a_click_runs_it_along_the_wall` now clicks twice in the 3D view, for a horizontal and for a vertical sweep.

Run here: the core's 194 tests around sweeps, fascias, reveals and mitres, and the desktop's 121 around sweeps, fascias, reveals, profile alignment and the 3D tools. All pass. `cargo fmt --check` and `cargo i18n check` are clean, and so is Clippy (Rust 1.101, whole workspace).

The full CI passed on every Linux and Windows job at 6f4bf1dd, before main at cd72e63d was merged in, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52169493911). It doesn't show green because one of its macOS jobs never started, for want of a machine; the other passed.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5P8Mr5DAdPnMtEE9Z
