<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

For #1244.

## In short

Select a wall and two dimensions show how far it is from the next wall on each side. On main these already open between the faces, and the ring at each end moves it to another line, which the next wall remembers. That covers most of the issue.

What was missing is a way to always work from location lines, for those who set walls out that way. Settings, Interface now has a box, **Measure a selected wall from its location line**. It is off to begin with, so nothing changes until it is ticked.

![The new box in Settings, under Plans](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/issues-1230/location-line-setting.png)

## What it does

With the box ticked, each end opens on its own wall's location line, whichever that is: the centre, a face, or a line of the core. A grid is measured to as before. The rings still move an end for the wall in hand; the next wall opens on its location line again.

The wall's length is still measured as it was, between the faces of the walls that close it, and so are walls that overlap.

The setting is the person's own, kept with the window's settings and not in the project.

## Tests

- All six location lines, on walls with an off-centre core.
- A grid and an overlapping wall are measured as before.
- The box in the window changes the wall that is selected, and the settings file keeps it.

Every Linux and Windows job of the full CI passes in our fork, run on #1315, #1316, #1317 and #1318 together: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52738430278). Its two macOS jobs were cancelled, so macOS is untested here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6m9TbD8AxyFFhca56
