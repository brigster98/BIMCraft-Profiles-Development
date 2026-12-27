<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #789**, which adds drafting views, and on #1160, which stands on #1158 and #1156. The diff here includes their commits until they merge.

## In short

Drafting views (#789) are drawings of the project's own, such as a typical detail. Lines, notes and regions go in them, but not a picture: a manufacturer's detail, a photo or a scan has to go somewhere else.

With this, a picture pastes and drops into a drafting view as it does into a plan: under the pointer, as large on paper as on a screen, and behind the lines so it can be traced over.

Copy and paste also work between drafting views and the project's other views, for notes and lines as well as pictures.

![A detail traced over a scan in a drafting view](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/paste-pictures/slice-4/bimcraft-drafting-light.png)

![The same in the other layout, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/paste-pictures/slice-4/ribbon-drafting-dark.png)

## What changes

- **Pictures in drafting views**: pasted, dropped, moved, resized, turned, cropped, brought to the front and sent back, as anywhere else. They print and go on sheets with their view, and are duplicated with it.
- **The clipboard** takes and gives what is drawn in a drafting view. A picture stays as large on paper between a sheet and a view. A wall or anything else of the model is refused, saying where it goes.
- **Drawn once**: the window keeps a drafting view's drawing until the project or the framing changes, instead of making it every frame, and a picture goes to the graphics card once for all the views that show it. Tests count both.
- **On today's main**: #789 is older than the Project Browser and the Arrange tools main has now. Here its drafting views are listed in that browser, as are the callouts that open them, they can be dragged from it onto a sheet, and Arrange orders what is drawn in them.

## Tests

New tests cover a picture under and over a region, on a sheet, duplicated and deleted with its view; copying between a sheet and a drafting view; a callout that only refers to a view taking none; and, in the window, pasting, dragging and resizing by hand, and a plan's picture pasted as itself. On today's main (5c49f45e) these pass on Linux with #789's own tests, and Clippy and the translations check are clean. The full runs are this pull request's own checks.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8MCbQJbaJbmxyRGBk
