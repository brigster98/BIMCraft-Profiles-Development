<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1214.** The diff here includes its commits until it merges.

## In short

A railing in a public building is two things at once: a guard that keeps people from falling, and a lower, thinner handrail to hold. Today a railing's rails are only bars at different heights. Nothing says which is which, and a handrail set beside the guard floats there with nothing carrying it.

Each rail now says what it is for, and a handrail can be carried on brackets, off the guard's posts or off a wall. One railing holds both, so they move, change and export together.

## Pictures

![A steel stair in a core, with a guard and its handrail on the open side and a handrail along the wall](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-core.png)

One railing with a guard and a handrail on brackets off its posts, and a handrail along the wall.

![A handrail on a bracket with a round plate on the wall](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-wall-bracket.png)

The bracket off a wall.

## What changes

- A rail is used as a guard, a handrail, both, or neither (`role`). IFC gets the guard as GUARDRAIL and the rest as HANDRAIL.
- A rail can have brackets (`bracket`): an arm under it, turned up into it, at each post or a set distance apart. Off a wall, each has a round plate. Width, drop, distance to the wall and material can be set.
- A bracket belongs to the rail it carries. Leave the rail out and its brackets go too; run the rail on and the brackets stay where they are.
- Edit Railing has a Purpose section for both.
- File format 51. Older files open unchanged.
- Brackets are part of the railing's own shape, which is kept and only made again when the railing, its type or a host changes. Turning the camera makes nothing again.

## Checked

- New tests for brackets off posts and off a wall, on level runs and up a stair, flipped, edited by hand and in IFC, and for each setting that is refused.
- The railing, stair and revision tests.
- The full CI passed on every Linux and Windows job at 6f59f66b, #1221's last commit, which holds all of this one, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52238365431). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
