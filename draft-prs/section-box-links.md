<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

Fixes #1207.

## In short

Turn on a 3D view's section box and it fits itself round the model, but it didn't count linked models. With only links in the project it refused, saying there was nothing to fit. With one small wall beside a linked house, it fitted the wall and cut the house away.

The box now goes round everything the view draws, links included.

![Before, above, and after, below: a small wall beside a linked house, the section box just turned on](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/issues-1230/section-box-links.png)

## What changed

- **Section Box**, turned on with no box yet, is fitted round the project and its links. An unloaded link isn't counted, as it isn't drawn.
- **Orient to View** does the same where the view it follows sets no limit (a plan without a crop, a section without a far clip). The view's own limits are read as before, so a link's levels don't move a plan's cut plane.
- **Linked 3D View**, following the plan of the highest level, reaches the top of a link that is taller than the project.

A box that is already set stays as it is.

The box is worked out from the model the views already draw, which is kept between edits, so turning the camera makes nothing again.

## Tests

- A project with only a link, a small wall beside a link, and an unloaded link.
- Orient to a plan and to a section with a link beside the project, with the plan's own cut plane kept.
- Linked 3D View on the highest level beside a taller link.

Each fails on main. Every Linux and Windows job passed in [a full run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52822894943) of #1315, #1316, #1317, #1318 and #1331 together in our fork, on the current main. Seen by hand in a picture of the 3D view before and after. No change in the file format.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6m9TbD8AxyFFhca56
