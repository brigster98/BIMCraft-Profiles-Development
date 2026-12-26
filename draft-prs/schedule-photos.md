<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1116, and through it on the schedule pull requests under it.** The diff here includes their commits until they merge.

## In short

Today a schedule can't show a picture. A furniture or fixture schedule with photos has to be put together by hand, with loose pictures laid beside the table, and they come apart as soon as a row moves.

With this, a schedule can have a column of photos. Paste one into a cell or load it from a file, and it belongs to that chair or that door from then on: sort, filter or add a row and the photo goes with it, on the sheet, in the PDF and in the Excel file.

WebP pictures come in now too, which is what most web pages give, and a phone's photo comes in the right way up.

![A furniture schedule with photos on a sheet](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-photos/photos-on-a-sheet.png)

![The same schedule in the window](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-photos/photos-in-the-grid.png)

## What changes

- **A parameter can hold a picture** (`image`), one for each type or each element. A cell takes a photo with Ctrl+V, or from files with a double click: several files at once fill the rows below. Delete, copy, fill and undo work as on any cell. *Insert Photo Column* in a heading's menu adds the column in one step.
- **Sorting, filters, CSV and IFC** see the picture's name. Formulas refuse it, with a reason.
- **On a sheet** the photo is fitted whole into its cell and its row is tall enough for it; the PDF holds it at up to 300 dpi.
- **In a workbook** the photo is over its cell with its name under it. The name is what comes back: a file brought back untouched changes nothing.
- **Pictures brought in** may be PNG, JPEG or WebP (`image-webp`, MIT or Apache-2.0), up to 64 million pixels, and are turned upright as the camera says. A project holds up to 256, and reads each from its file only when it is first shown. HEIC, AVIF, GIF, BMP and TIFF are refused with a line on what to do.
- In the window a photo is scaled and sent to the graphics card once, however the grid is scrolled or zoomed and however many cells of a sheet show it.
- A photo nothing uses any more leaves the project with the edit that let it go. Opening reads only each picture's size: a project of 240 photos (1024 x 768) opens in 0.7 s at 95 MB in a debug build.

A project with a photo parameter can't be read by a version without this.

## Tests

New tests cover the value, its refusals, saving, copying into another project, the sheet, the PDF, the workbook and its way back, the picture formats, and pasting, loading, copying and clearing in the window. The desktop suite passes (3,180; one graphics card test fails on software graphics, with or without this change), and so does Rune's (1,227). The core's pass: 4,997 unit tests, 410 of whole files and the sweep of bad input over every command. The other crates' 737 pass too.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5HeTBG4VSDywQNcWy
