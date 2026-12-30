<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

Fixes #1259.

## In short

In a very wide window on a sharp screen, the lines, levels and picks of a section drifted away from the building under them, more the farther from the middle. They now stay together at any window size.

**DWills found the cause and posted a tested fix in the issue. The fix for sections here is that one.** The 3D view had the same fault, so it is fixed too.

![Before, above, and after, below: a section in a very wide window, a selected wall and the lines over the picture](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/issues-1230/wide-section.png)

## Why

A section's building is a picture, with the lines drawn over it. The picture is at most 4096 pixels a side. A wider drawing area had its width cut to that, but its scale was not cut with it, so the picture was stretched to fill the view and the lines were not.

Now one number, how many pixels a point has, is brought down for the width, the height and the scale alike (`section_worker::density`). Above 4096 pixels the picture is a little softer, and in its place. DWills's other idea, drawing it in tiles so that it stays sharp, is a larger job and isn't here.

In the 3D view the camera follows the same number, so the building keeps its size on screen while the window is made wider.

## Tests

- A section 5112 pixels wide, one as tall, and an ordinary one: any point is in the same place in the picture and in the drawing over it.
- The 3D view made wider than 4096 pixels and back: the picture fills the view pixel for pixel, and the model's corner stays where it was.

Turning the camera rebuilds nothing more than before.

Every Linux and Windows job of the full CI passes in our fork, run on #1315, #1316, #1317 and #1318 together: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52738430278). Its two macOS jobs were cancelled, so macOS is untested here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6m9TbD8AxyFFhca56
