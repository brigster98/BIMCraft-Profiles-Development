<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Draft, being rebuilt on dansity's keynote list from #1078.** This PR has a keynote list of its own today. That list is going away. What will be left is what #1078 doesn't have, connected to its list:

- a Keynote tool that places notes in a view,
- tags that read the number of a wall layer or a material,
- adding and editing notes inside BIMCraft, beside loading them from a file.

The legend stays #1078's. dansity's commits will come in under dansity's name, with the rest of their schedule work.

Until the new commits are here, the code and the text below still describe the first version. It depends on #1085 (joined windows) and #1059 (schedules), and the diff includes their commits until they merge.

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

- A key on each sheet that lists only the notes used there. It waits for the schedule rows of #1051.
- Files are format 25, the number #1059 takes too. Whichever of the two lands second takes the next one.

## Tests

- The full engine suite, before the last small merge of #1059: 4,995 passed. Two failed: one was a real mistake, now fixed and passing (a type parameter was allowed on materials), and one is a time limit that passes when run alone.
- The full desktop suite: 3,172 passed. One fails, a graphics card test that also fails on this machine without these changes.
- The engine's tests of keynotes (21) and key tables (18) pass on the newest commit, and clippy is clean.
- The sweep of bad input over every command passed in this PR's checks here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
