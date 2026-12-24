<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Draft.** Built and working. The full test suites are still to run.

**Depends on #1089 (keynotes on the drawing).** The diff here includes its commits, and those under it, until they merge. Its own change is the last commit, "A tag may have words of its own round what it says".

## In short

A tag says what its type says. To write "TYP." after one keynote you had to make a new tag type, or put a loose text note beside the tag and move the two together.

With this, any one tag can have its own words around what it says. The number still comes from the model and still updates. Only the added words are typed.

![A keynote with TYP. after it and VERIFY IN FIELD under it](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/keynotes/tag-words.png)

## What it does

- Select a tag, and Properties has Before, After, Above and Below, the same four that a dimension has.
- Before and After go on the tag's own line. Above and Below are lines of their own. The tag's shape grows to hold them.
- It works for every kind of tag: doors, windows, rooms, walls, materials and keynotes.
- Other tags of the same type stay as they are.
- A tag with nothing to say is still flagged as empty, and the added words don't hide that.
- Schedules and keynote legends don't read the added words.
- Command: `modify {id, prefix, suffix, above, below}`.

## Tests

- New: the words on one tag and not on its neighbour, with a type and without, the shape around them, a file saved and read, bad input refused, and typing them in Properties.
- Related: 139 tag, keynote and classification tests in the engine and 177 tag and Properties tests in the window pass.
- Not run yet: the full suites and the sweep of bad input over every command.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
