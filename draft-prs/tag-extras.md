<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Draft. Depends on #1085 (joined windows).** The diff here includes the commits under it until they merge.

## In short

On a sheet or a PDF, a tag with a solid background hides the hatch and lines behind it. Send the same drawing to a consultant as DXF or DWG and the hatch runs straight through the words.

Now the background goes with the drawing, so the words stay readable in their file too. And one tag type can serve elements of any kind, for the drawings where doors, walls and columns should all be tagged the same way.

## What it does

- The white behind tags, dimension text and masking regions is written to DXF as a wipeout. A tag type with a clear background writes none. DWG export goes the same way.
- A tag type of `multicategory` reads the built-in fields the kinds share, such as Category, Type and Mark.
- Select tags of different kinds and the Type Selector offers the types that fit them all.

## Still to do in this draft

- A masking region with a hole writes no wipeout yet.
- An imported CAD drawing is still written over the tags.
- The file doesn't yet tell the reader to hide the wipeouts' frames.
- A `multicategory` type can't read a project parameter yet, even one every kind has.

## Tests

- 228 engine tests of DXF, tags and schedules passed, the 11 of the DWG bridge, and the 34 window tests of tags.
- The DXF files were read back and audited with ezdxf: no errors, and the wipeout stands behind the words.
- **Still running:** the full suites. Clippy is clean. This stays a draft until they pass.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
