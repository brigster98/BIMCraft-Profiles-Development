<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

Fixes #1310.

## In short

Hide the doors in a plan and their openings stay, and a door demolished in an earlier phase leaves its hole filled in. Put that plan on a sheet and both were gone: the wall ran through as if there had never been a door.

A sheet now shows its view as the view shows itself.

![Before, above, and after, below: a hidden door's opening and a demolished door's infill on the sheet](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/issues-1230/hidden-openings.png)

## Why

A viewport copied only the parts of the drawing that belong to an element. A hidden door's opening and the infill of a demolished one belong to none, so they were left behind. `sheet::view_into` now copies all of it.

One thing came along with that. A section's drawing letters its own name in the corner, also with no element, and on a sheet the viewport already letters it. A section drawn for a sheet now leaves its name out, as a plan drawn for a sheet already did.

## Tests

- The issue's case: the opening and the infill are on the sheet as they are in the plan.
- A section on a sheet has its name once.

Seen by hand in a picture of the sheet before and after. No change in the file format.

Every Linux and Windows job of the full CI passes in our fork, run on #1315, #1316, #1317 and #1318 together: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52738430278). Its two macOS jobs were cancelled, so macOS is untested here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6m9TbD8AxyFFhca56
