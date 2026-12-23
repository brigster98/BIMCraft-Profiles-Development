<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1046, #1054, #1060, #1071, #1072 and #1073.** The diff here includes their commits until they merge.

## In short

Siding shows in elevations on straight, upright walls only. A curved bay or a leaning wall beside them is blank, and a leaning one can't be lined up.

With this change a curved wall shows its hatch too. The courses run level with the walls next to it, and the joints close up as the wall turns away, as they do on a real bay. Both kinds of wall can be aligned, moved, turned and locked in elevations and sections, like any other.

A course on a bay can be locked to a level, so it stays with the level when that moves.

![A bay and a leaning wall beside straight ones, and the two with their hatches turned](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/hatch-all-views/curved.png)

*A bay and a leaning wall beside straight ones, and the two with their hatches turned*

## What changed

- Two commits: slanted walls, whose courses are laid up their own side, and upright curved walls.
- `fills/round.rs`: the wall's side is rolled out by its own radius, the pattern laid on it and bent back.
- On a curved wall Align takes a level or an upright line, and the padlock a level one. Any other line is refused in words.
- Joints are left out where they would be under a pixel and a half apart.
- A wall both curved and slanted shows none yet.

## Tests

The full suites pass on this branch: 4,953 engine tests and 3,127 window tests, and the integration, command line and translation tests. One window test fails for want of a real graphics card, as it does on main. Clippy (1.100) and the translation check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9me4LLseAj4NhdbJh
