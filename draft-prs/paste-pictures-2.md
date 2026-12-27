<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1156.** The diff here includes its commits until it merges.

## In short

Today a picture file dragged from the desktop onto a drawing is taken for a project and fails to open. A picture already in a drawing can't be copied into an email or another program.

With this, drop one file or several on a plan or a sheet and they appear there side by side. Copy a picture that is in a drawing, and it pastes into any other program.

Placing pictures gets easier too. The right-click menu brings one to the front or sends it back, and on a sheet its corners can be dragged to resize it.

![A picture on a sheet with its corner grips and the right-click menu](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/paste-pictures/slice-2/bimcraft-sheet-light-menu.png)

![The same menu in a plan, in the other layout](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/paste-pictures/slice-2/ribbon-plan-dark-menu.png)

## What changes

- **Dropping files**: PNG, JPEG and WebP files go in the plan or onto the sheet they are dropped on, side by side and four to a row, with the middle of them all under the pointer. It is one undo step, and all of them are selected. A file that can't be read, such as a HEIC photo, is named with what to do about it, and the others are placed. Any other kind of file opens as it did.
- **Where a drop lands**: the system tells a window nothing of the pointer while files are dragged. The pictures wait for its next move, a second at most, and then go in the middle of the view. Reading a 12-megapixel phone photo takes about a quarter of a second, by a measured decode and an estimate of the rest.
- **Copying out**: with one picture selected, Ctrl+C puts its pixels on the system clipboard, mirrored if it stands mirrored. Pasted back in a plan or on a sheet it is the picture it was, as large on paper, and the project keeps one copy of it. A PDF's page and a linked file are copied as themselves, so another window gets their lines and their file.
- **Bring to Front and Send to Back** in the right-click menu, for one picture or several.
- **Corner grips on a sheet**, as in a plan.
- **A picture beside the building** now prints with its plan, and shows where the plan stands on a sheet. Before, what a plan takes in reached round its walls and notes but not its pictures, so one outside them was cut off. A plan already on a sheet grows by the pictures it shows.

## Tests

New tests cover where dropped files land and how they are spaced, a drop with the pointer off the window, a file that can't be read, a drop where no picture goes, a picture copied out and pasted back, the two menu items, a picture beside the building in a print and on a sheet, and a corner dragged on a sheet.

On today's main (5c49f45e) the new tests and the window's tests of pictures and the clipboard pass on Linux, and Clippy and the translations check are clean. The full runs are this pull request's own checks; they all passed before main was merged in. The files dropped and the clipboard are tested through the window's own events; a round trip through the Windows clipboard has not been tried by hand yet.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8MCbQJbaJbmxyRGBk
