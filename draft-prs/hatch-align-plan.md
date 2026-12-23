<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Follows #1046** (surface patterns in elevations), so please take that one first. This branch works without it, but both change the same lines of a few docs and the translation catalogs. We'll merge main into this one once #1046 is in.

## In short

A filled region, a floor or a toposolid can show a pattern of real lines, such as pavers or tiles. Today Align can slide that pattern onto a line, but only if the two already run the same way, so paving beside an angled wall has to have its angle worked out and typed.

With this PR, Align turns the whole pattern as well: click the wall, click any line of the pattern, and the paving runs square to the wall. An open padlock appears, and clicking it makes the pattern follow the wall when the wall is moved or turned.

Nothing locks by itself. Turning or moving a locked pattern by hand unlocks it, and the status line says so.

![Paving before, aligned to the wall with the open padlock, and locked: the wall turned and the paving followed](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/hatch-align-plan/align-and-lock.png)

*Paving before, aligned to the wall with the open padlock, and locked: the wall turned and the paving followed*

## How it works

- `align_pattern {id, line, to, lock}` and `rotate_pattern {id, about, angle}` are the two new commands. Both change the pattern alone, never its element.
- Align turns the short way, then moves the pattern across the reference only, so its joints along the line stay where they were.
- `pattern_lock` on filled regions, floors and toposolids holds which line of which element the pattern follows, and how it lies on it (degrees and millimetres). `fills/lock.rs` lays each locked pattern again after a command. The reference never follows the pattern.
- A lock ends when the pattern alone is moved or turned, when its reference is deleted, on a copy made without its reference, or by a click on the shut padlock. The pattern stays as it lies.
- Align's Options Bar has a tick, Lock to the line picked, off at first. With it on, whatever Align lines up is locked straight away, elements too.
- With one of these elements selected, Tab over a line of its pattern picks the pattern: Rotate then turns it, and Delete puts it back level from the project's zero.

## Files

`pattern_lock` is a new optional field, left out when there is none. The format number stays as it is, since main's hasn't been released.

## Not in this PR

- Patterns on walls and roofs in elevations. #1046 draws them; aligning them there is the next step.
- Locking to a floor's edge or a reference plane. Neither gives a line that a lock can hold in plan yet. Align still lines a pattern up with one, and the status line says it isn't locked.

## Tests

At 0fe8825b: 4,904 engine tests and 373 separate engine and CLI checks pass, the hostile-input sweep included (18 engine tests are marked ignored); 3,114 window tests pass, and one (the section box caps on the card) fails only for want of a real graphics card here, as it does on main. Clippy 1.100 and `cargo i18n check` are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9me4LLseAj4NhdbJh
