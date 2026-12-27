<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1158**, which stands on #1156. The diff here includes their commits until they merge.

## In short

Today a picture goes in a floor plan or on a sheet, and always stands square and whole. An elevation, where a sky, trees or a photo of the street would help most, takes none.

With this, pictures paste and drop into sections, elevations and their details as well. One sent to the back stands behind the building and shows only around it, on screen, on a sheet and in print.

Any picture can also be turned and cropped, by dragging it or by typing the angle.

![An elevation with trees and sky behind the house, and a second picture in front, turned and cropped, with its grips](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/paste-pictures/slice-3/bimcraft-section-light.png)

![The same in the other layout, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/paste-pictures/slice-3/ribbon-section-dark.png)

![The elevation on a sheet](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/paste-pictures/slice-3/bimcraft-section-on-sheet-light.png)

## What changes

- **Sections, elevations and details** take a pasted or dropped picture. It comes in front, where the building doesn't hide it, and Send to Back puts it behind.
- **Behind the building**: only when a section holds a picture at the back is its paper made clear. A section without one takes the same path as before, and a test checks that nothing is made for the back of it.
- **Turning**: a round grip over the top of a selected picture turns it, stopping at every 15 degrees. Properties has its Rotation. Rotate and Mirror now work on pictures about any line; before, a turned picture stayed upright and a slanted mirror was refused.
- **Cropping**: a bar on each edge cuts the picture back. What is left stays where it was, as large as it was. Reset Crop in the right-click menu brings all of it back, since the project still holds the whole picture.
- A placed PDF page turns and crops too, still drawn as sharp lines, and what is cropped off isn't snapped to.
- **At the edges**: a turned picture stops at its view's frame on a sheet, at a crop region and at a printed region. A section that isn't cropped takes in the pictures beside and over the building, as a plan now does.

## Limits

- The file format's number is 41, which #1156 takes for pictures on sheets. A build that reads up to 40 says the file is newer than it can read.
- In a PDF/A-1 file, which allows nothing see-through, a picture behind a section is printed as finely as the section's own shading, not at 300 dpi.

## Tests

New tests cover a picture behind and in front of a wall, in the section and on a sheet; a section with none drawn as before; a detail's own picture; turning and mirroring about any line; a turned picture stopping at its view's frame; cropping and showing whole again; and, in the window, pasting, dragging, cropping and turning by hand. On today's main (e81377e0) these pass on Linux with the engine's tests of pictures, PDFs, sheets, sections and snapping, and Clippy and the translations check are clean. The full runs are this pull request's own checks.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8MCbQJbaJbmxyRGBk
