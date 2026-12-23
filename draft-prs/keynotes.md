<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Draft. Depends on #1085 (joined windows) and #1059 (schedules).** The diff here includes the commits under it until they merge.

## In short

Many offices number their notes. A detail says `W-01` with a leader, and one list says what W-01 means. Today each note is typed by hand, so the same note ends up worded three ways.

Now a project can hold one list of notes, and a Keynote tool that puts them on drawings. Click a layer in a wall section and the tag reads the number and the words from the list. Change the list and every tag follows.

![The Keynote tool in a section](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/keynotes/keynote-tool.png)

## What it does

- The list is a key table named Keynotes: a number and its text. It can be written in the app or imported from a spreadsheet, or from the tab-separated text file many offices already keep.
- Annotate > Tag > Keynote tags the layer under the pointer, or the whole element with Tab. A layer's number is its material's. An element's is its type's, or its material's while the type has none.
- Where there is no number yet, the tool asks for one, and says whether it goes to every tag of that material or type, or to this place only.

![Asking for a number](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/keynotes/keynote-number.png)

- A note can also stand on a place with nothing to number, such as "patch to match" over drawn detail.
- Double click a keynote to change its number.
- Commands: `tag {keynote}`, `tag {note, at}` and `keynote {id, key, here}`.

## Not in this PR

- A key on each sheet that lists only the notes used there. It needs #1051.
- Files are format 25, the number #1059 takes too. Whichever of the two lands second takes the next one.

## Tests

- The engine's tests of keynotes (20) and key tables (18), and the window's tests of keynotes, key tables and icons (37), passed.
- **Still running:** the full engine and desktop suites, the sweep of bad input over every command, and clippy. This stays a draft until they pass.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
