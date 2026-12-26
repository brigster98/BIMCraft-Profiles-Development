<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1145.** The diff here includes its commits until it merges.

## In short

Today a screenshot or a photo you have just copied can't go straight into a drawing. You save it to a file, insert the file into a plan, and a sheet takes no picture at all.

With this, Ctrl+V puts it there. The picture appears under the pointer, already selected, in a plan or on a sheet, at the size it had on the screen or a little smaller where the view is tight. Drag it where it belongs.

Several pictures don't slow a drawing down: each is sent to the graphics card once, however many views show it.

![A picture pasted on a sheet, beside a plan that has one behind its walls](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/paste-pictures/ribbon-sheet-light.png)

![The same picture in the plan, in the other layout](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/paste-pictures/bimcraft-plan-light.png)

## What changes

- **Pasting a picture**: Ctrl+V, the Paste button and Paste in the right-click menu, which puts it where the menu was opened. A copy of elements still pastes as elements, and a note being typed still takes the text. Where a program copies text and a picture together, as spreadsheets do, the picture is what goes in. A 3D view, a section or a ceiling plan says where pictures go.
- **On a sheet** a picture lies over the views and under the sheet's own lines and notes, or over everything with Draw in Front. It moves, copies, mirrors and deletes like anything else there. In a plan it shows in that plan only.
- **`image`** takes a file's bytes as `data`, and a sheet as its `view`. As it reads no file, a guest in a shared session and a plugin may use it.
- **Opening a project again** keeps a placed picture at its full size, up to 4,096 px a side, where it came back at 1,024 at most.
- **Copying a picture between a plan and a sheet** keeps its size on paper.
- **Less work for each picture**: a drawing no longer carries its pixels, only which part of which picture lies where. The window draws that from one texture kept through pans, zooms and edits, at up to 2,048 px a side until a view zooms in on it, and a plan with a picture behind it keeps its lines on the graphics card as other plans do. A PDF holds the picture itself, up to 300 dpi, in grey where the print is grey.
- A picture placed nowhere any more leaves the project with the delete that let it go.

The file format's number stays the one the schedule pull requests take (25), so this lands with them. A build of that row without this one can't open a project that has a picture on a sheet. Should the row be released first, this takes a number of its own.

Not yet: a ceiling plan takes no pictures, and a picture on a sheet is resized in Properties, its corner grips coming next.

Next, each in its own pull request: dropping a file in from the desktop and copying a picture out; sections and details, with turn and crop; drafting views.

## Tests

New tests cover the sheet, the plan, order, saving, copying between the two, the PDF, undo, what is refused, and in the window where a paste lands, what a mixed clipboard gives, and that a picture is uploaded once through a pan, a zoom, an edit and a second view.

On Linux the window's 3,196 tests pass but one, which draws a section box's caps on a graphics card and fails on that machine without this change too. Of the engine's 5,017, 18 are timings run by hand and 4,998 pass there; the last, the slow sweep that gives every command hostile values, passes in this pull request's own checks. Clippy and the translations check are clean.

Reading in a 12-megapixel phone photo takes about a quarter of a second, once, when it is pasted.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8MCbQJbaJbmxyRGBk
