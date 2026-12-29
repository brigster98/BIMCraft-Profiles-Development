<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Place a hidden line or wireframe 3D view on a sheet and zoom in, and its lines break into steps. Small parts such as balusters run together into a dark smear, because the view is a stored picture, stretched as you zoom.

With this those views are lines on screen, sharp at any zoom, as #1245 does for sections and elevations.

What a 3D view draws is also kept while you work on the sheet itself. Moving a view, editing a title or typing a note no longer draws the 3D views again.

![A corner of a house on a sheet, zoomed in: hidden line above and wireframe below, before on the left and after on the right](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sharp-lines/before-after-3d.png)

## What changes

- **Wireframe** is the model's own edges, projected, with the bits of one edge joined.
- **Hidden line** is traced the way #1245 traces a section, at twice the picture's resolution, so parts down to 0.1 mm on paper stay apart. It works in parallel views, through a camera and in a section box, whose cut faces keep their outlines and patterns.
- **Shadows and scan points** aren't lines, so they stay a picture under the lines. A shaded view stays a picture as a whole.
- **Line weights and colours**: edges take their category's projection weight and the view's own overrides, as sections do on the same sheet. Thin Lines thins them.
- **Broken edges are whole.** Where an edge runs very close to another, the traced line could come out in dashes. Bits of one edge are now joined over gaps up to 0.2 mm on paper, never past the edge's own end. Sections and elevations get this too, on screen and in a PDF with **Vector projected edges**.
- **One limit for a sheet**: its 3D views share 100,000 lines, so a pan stays smooth. Past that the busiest view becomes a picture, and the status bar names it once.

## Not in it

PDF and image export are untouched: a 3D view is still a picture there, so its line weights on screen and on paper can differ.

## Speed

Time to draw the sheet, on a four-core cloud machine, release build. It happens once when the sheet opens or the model changes, never on pan, zoom or hover.

| View on the sheet | Picture before | Lines now | After moving the viewport |
|---|---|---|---|
| Sample house, 1:50, hidden line | 0.17 s | 0.44 s | 0.004 s |
| Sample house, 1:50, wireframe | 0.18 s | 0.02 s | 0.005 s |
| A detailed whole house, 1:100, hidden line (32,000 lines) | 3.0 s | 7.3 s | 0.8 s |
| The same house, wireframe (149,000 lines, so it stays a picture) | 6.5 s | 6.5 s | 0.9 s |
| A 4-storey tower, 1:200, hidden line (35,000 lines) | 9.2 s | 18.3 s | 3.8 s |

So a hidden line view takes about two to three times as long the first time, and after an edit of the model. Editing only the sheet used to cost the full picture each time.

## Tests

- New engine tests compare the lines with the picture they replace, pixel by pixel: for both styles, parallel, through a camera and in a section box, they differ by under 0.5% either way.
- Others check that an edit of the sheet draws no 3D view again and one of the model does, that a sheet over its limit falls back to a picture, and that a PNG and a PDF keep theirs.
- A window test opens a sheet with each style and checks it is lines.
- Formatting, clippy, the translation check and the window's sheet tests pass. So do 977 engine tests (the 3D view, sheets, sections, tables, exports), none failing.
- The full CI passed on every Linux and Windows job at 422ca2c8, run in our fork, the core on Windows and the random edits of a section included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52413304107). It doesn't show green because its macOS jobs never got a machine. Main (#1279) has been merged in since; [a full run on it](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fpr-1264) is going.
- Looked at in the light and dark looks, and dark with a light canvas.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5qmEqFMGSTLjJhibs
