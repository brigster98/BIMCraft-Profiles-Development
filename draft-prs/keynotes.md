<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Rebuilt on dansity's keynote list.** The list this PR used to have is gone. It now adds to dansity's (#1078, here through #1113), whose commits are in it under dansity's name.

**Depends on #1113 (schedules and the keynote list) and #1085 (joined windows).** The diff here includes their commits until they merge.

The full test suites pass on this new version, and so does the sweep of bad input over every command. A legend that lists only the notes on its sheet is #1119, a small PR of its own on top of this one. It also carries #1122's one commit, so the checks can run.

## In short

Many offices number their notes. A detail says `W-01` with a leader, and one list says what W-01 means. #1078 brings that list into a project, gives numbers to types, and makes the legend.

This PR puts the notes on the drawing. Click a layer in a wall section and the tag reads its number and its words. The notes can also be written and changed inside BIMCraft, so a separate text file becomes optional.

![The Keynote tool in a section](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/keynotes/keynote-tool.png)

## What it does

- Annotate > Tag > Keynote tags the layer under the pointer, or the whole element with Tab. A layer's number is its material's. An element's is its type's, or its material's while the type has none.
- Where there is no number yet, the tool asks for one, and says whether it goes to every tag of that material or type, or to this place only.

![Asking for a number](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/keynotes/keynote-number.png)

- A note can also stand on a place with nothing to number, such as "patch to match" over drawn detail.
- Double click a keynote to change its number.
- The Classification Manager's System tab has the keynotes as a table to type in, in the same grid as Key Tables. Notes sit under the note they are grouped under. Changing a number or its words changes everything that has it. Deleting a note that is in use asks first, and what has it keeps its number and words.

![Keynotes typed in the Classification Manager](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/keynotes/keynote-list.png)

- The legend and the keynote check count materials, layers and noted places too.
- Commands: `tag {keynote}`, `tag {note, at}`, `keynote {id, key, here}`, and `rows` and `remove_rows` in `classification_table`.

## What changes in #1078's code

- Materials can hold Keynote Number and Keynote Title, in the same two parameters as types.
- A legend has rows for keynotes tagged on layers, trims and places. Its other rows are as they were.
- Published classification tables still can't be edited. Only the office's own keynotes can.

## Tests

On this version so far:

- The engine's 22 keynote tests and 398 related tests pass.
- Window: the tests of keynotes, classification and schedules pass.
- Clippy is clean.
- Full suites, run on #1119 and #1120 merged together on top of this: the engine's 5,088 tests and its 432 in separate files pass, and the window's pass but one, a graphics card test that needs a real card.
- The sweep of bad input over every command passed in the checks here.
- Both of those ran before the last merge, which brought #1122's lint fix and four fixes to the schedule grid's keys. After it Clippy 1.101 is clean, and the 118 window tests of keynotes, tags and the schedule grid pass, run on #1119.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
