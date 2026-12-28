<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Draft: it works, and the full test run has passed._

## In short

Place an elevation on a sheet, zoom in, and the roof's slope breaks into steps. What a section or an elevation shows beyond its cut was a stored picture there, stretched as you zoom, while everything else on the sheet was lines.

With this, those edges are lines too, sharp at any zoom, and close-set parts such as a window's frame stay apart where they ran together into black.

They are worked out once for a state of the model. Zooming, panning and hovering redo nothing, and a sheet takes about as long to open as before.

![A roof's slope and a window on a sheet, before and after](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sharp-lines/before-after.png)

## What changes

- **On screen**, a sheet's sections, elevations and the details of them show the lines a PDF has with **Vector projected edges**. The export settings and their defaults are untouched.
- **Each line lies on the model's own edge.** The picture's pixels still decide which edges show; a new step (`view3d/projected_lines.rs`) then puts each on the surface's side, on the line where two surfaces meet, or on the cut. The PDF with that setting on gets the same exact lines.
- **Line weights**: these lines now have their category's projection weight on the sheet, as the PDF with the setting on has. The default PDF still prints the picture, so there the two can differ. Thin Lines thins them as it does the rest.
- **A view with too many edges** keeps its picture, the status bar names it once, and it isn't tried again after every edit.
- **A picture placed at a view's back** shows beside the model under these lines, on screen and in the PDF with that setting on, which left it out until now.
- **A scan's points** stay a picture, and so do 3D views on a sheet. Hidden line 3D views could follow in a pull request of their own.

Known limit: a part narrower than 0.2 mm on paper, such as thin sloped trim, can come out in dashes when zoomed far in.

## Speed

Drawing a sheet, picture against lines, release build: a whole house's elevations 6.9 s and 6.5 s, its sections 3.2 s and 3.2 s, the sample house's A102 about 0.2 s both ways. A view too busy to trace costs both once, 0.45 s for 0.2 s in the case tried, and only the picture after that.

## Tests

New tests check that a gable and a wall in front of it lie on the model to a hundredth of a pixel, that a strip thinner than a pixel gets no teeth, that the screen's lines are the PDF's, that a busy view keeps its picture and says so, that a scan stays in a picture of its own, and, in the window, that the sheet's drawing is the same one after a zoom, a pan and a hover.

On today's main (cd72e63d) the engine's tests of traced edges, sheets, scans, tables and crops pass (240, and 35 in the separate files nearby), the window's of sheets and pictures too (75), and Clippy 1.101, formatting and the translations check are clean. Before main was merged in, the engine's whole suite passed (6,392), and so did the window's but for the graphics card's section box caps, which fails here on a software driver and which this doesn't touch.

The full CI passed on every Linux and Windows job at 77074cf7, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52293936093). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5qmEqFMGSTLjJhibs
