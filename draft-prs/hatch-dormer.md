<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1046 and #1054.** The diff here includes their commits until they merge.

## In short

With #1046, a wall's surface pattern, such as siding, shows in elevations, but it always runs level from the project's zero. There is no way to line it up with anything.

With this change, Align and Rotate work on it there, as they do on patterns in plan. Pick an edge, a level or a roof's slope, then a line of the pattern, and the whole pattern on that side of the wall moves and turns to match. The siding beside a dormer can follow the main roof's slope, for example.

Click the padlock and the pattern stays with what it was aligned to: change the roof's pitch and the siding follows. Turn it by hand and it lets go.

![A dormer's siding before, and aligned to the main roof's slope, with the padlock open](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/hatch-elevations-align/before-and-aligned.png)

*A dormer's siding before, and aligned to the main roof's slope, with the padlock open*

## What changed

- `Wall::surface_patterns`: where the pattern on each side of a wall starts, how far it is turned, and what it is locked to. The other side is never touched.
- `align_pattern` and `rotate_pattern` take a `view` for a wall's side, and a lock may name a roof's slope by its footprint edge.
- Align in a section or an elevation picks what a dimension measures to there, a roof's slope seen edge on, or another pattern's line.
- Tab picks the pattern of the wall selected; Rotate turns it and Delete puts it back.
- Flip, mirror, scale, split and a stretched wall carry the pattern with them.
- Straight, upright walls only. Roofs' own patterns and curved walls come later.

## Tests

At cce4cc64: 4,929 engine tests and 373 separate engine and CLI checks pass, the hostile-input sweep included (19 engine tests are marked ignored); 3,119 window tests pass, and one (the section box caps on the card) fails only for want of a real graphics card here, as it does on main. Clippy 1.100 and `cargo i18n check` are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9me4LLseAj4NhdbJh
