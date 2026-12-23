<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1046, #1054, #1060, #1071 and #1072.** The diff here includes their commits until they merge.

## In short

A roof's shingles or slates show in elevations, but not in plans, and nothing can line them up.

With this change a roof plan shows them too, and they are the same courses the elevation shows: drawn closer together from above, as a sloped roof looks, starting at the eave and meeting at the hips. Each slope's hatch can be aligned, moved and turned on its own, in a plan, a section or an elevation, and every view shows the change.

A roof's ridge, hips and eaves are lines to align to. Where one roof runs under another, such as a porch under the main eave, the lower one's hatch stops at the upper one.

![A roof's hatch turned on one slope, in the plan and in an elevation](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/hatch-all-views/roofs.png)

*A roof's hatch turned on one slope, in the plan and in an elevation*

## What changed

- `Roof::surface_patterns`: how the pattern on each slope lies, by the footprint's edge it rises from. `modify` changes the slopes it names and leaves the others.
- `align_pattern`, `rotate_pattern` and `move_pattern` take a roof's `edge`, or find the slope from `line`.
- Changing the footprint keeps each slope's hatch on its slope. A slope that goes, for example made a gable, is named in the reply.
- There is no padlock on a roof: the hatch belongs to its slope and goes with it.
- **What changes in existing files:** a roof whose material names a surface pattern now shows it in plans.
- Not in this one: laying the pattern of a flat or an extruded roof. It shows, and the commands say why it can't be laid yet.

## Tests

The full suites were run on the last pull request of this series, which holds this one: 4,953 engine tests and 3,127 window tests pass, and so do the integration, command line and translation tests. One window test fails for want of a real graphics card, as it does on main. This branch's own Clippy and translation checks are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9me4LLseAj4NhdbJh
