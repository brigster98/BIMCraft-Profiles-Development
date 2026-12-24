<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Draft. Depends on #1085 (joined windows).** The diff here includes the commits under it until they merge.

## In short

On a sheet or a PDF, a tag with a solid background hides the hatch and lines behind it. Send the same drawing to a consultant as DXF or DWG and the hatch runs straight through the words.

Now the background goes with the drawing, so the words stay readable in their file too. And one tag type can serve elements of any kind, for the drawings where doors, walls and columns should all be tagged the same way.

## What it does

- The white behind tags, dimension text, masking regions and view heads is written to DXF as a wipeout, a region with a hole included. A tag type with a clear background writes none. DWG export goes the same way.
- An imported CAD drawing is written where the plan draws it, under the tags instead of over them.
- The file asks for no frame round a wipeout, so no white box shows round the words.
- A tag type of `multicategory` reads the fields the kinds share, such as Category, Type and Mark, and any project parameter at least one kind has. A kind without a value leaves that part out.
- Its Category reads "Structural Column", in the project's language.
- Select tags of different kinds and the Type Selector offers the types that fit them all.

## Good to know

- Every new project holds the starter "Multi-Category Tag", which the version under this one can't read. So this should not land after a release that has #1085 but not this, unless the file format number goes up.

## Tests

- The full engine suite passed: 5,320 tests. Clippy is clean.
- The full desktop suite: 3,140 passed. One fails, a graphics card test that also fails on this machine without these changes.
- The DWG tests pass (11), with a check that a DWG keeps its own drawing variables beside the one that hides mask frames.
- The DXF files were read back and audited with ezdxf: no errors, and drawn beside the program's own picture they hide the same things.
- **Still running:** the sweep of bad input over every command, in this PR's own checks. This stays a draft until they pass.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
