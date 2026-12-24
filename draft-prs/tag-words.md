<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

Built and working. The full test suites pass, and so does the sweep of bad input over every command. It also carries #1122's one commit, so the checks can run.

**Depends on #1089 (keynotes on the drawing).** The diff here includes its commits, and those under it, until they merge. Its own change is the commits from "A tag may have words of its own round what it says" on.

## In short

A tag says what its type says. To write "TYP." after one keynote you had to make a new tag type, or put a loose text note beside the tag and move the two together.

With this, any one tag can have its own words around what it says. The number still comes from the model and still updates. Only the added words are typed.

![Door tags with (E), TYP. and VERIFY IN FIELD outside their shapes](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/keynotes/tag-words.png?v=3)

## What it does

- Select a tag, and Properties has Before, After, Above and Below, the same four that a dimension has.
- The added words stand outside the tag's shape, which keeps its size, so a mark reads the same across a sheet. A tag with no shape has them in its own lines.
- The leader keeps clear of them: toward a side with a word it starts at that word's end, and past a word under the shape it leaves another side or turns a corner. A tag that stands by itself moves out far enough for words under it to clear the door.
- It works for every kind of tag: doors, windows, rooms, walls, materials and keynotes.
- Other tags of the same type stay as they are.
- A tag with nothing to say is still flagged as empty, and the added words don't hide that.
- Schedules and keynote legends don't read the added words.
- Command: `modify {id, prefix, suffix, above, below}`.

## Tests

- New: the words on one tag and not on its neighbour, with a type and without, the shape staying its size, leaders clear of the words for each shape, the tag clear of its door, a file saved and read, bad input refused, and typing them in Properties.
- Related: 141 tag, keynote and classification tests in the engine pass.
- Full suites, run on #1119 and #1120 merged together: the engine's 5,088 tests and its 432 in separate files pass, and the window's pass but one, a graphics card test that needs a real card.
- The sweep of bad input over every command passed in the checks here.
- Both of those ran before the last merge, which brought #1122's lint fix and four fixes to the schedule grid's keys. After it Clippy 1.101 is clean, and the 118 window tests of keynotes, tags and the schedule grid pass, run on #1119.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
