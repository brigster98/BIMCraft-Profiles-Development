<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1079.** The diff here includes the commits under it until they merge.

## In short

Delete a door and its tag goes too. Draw another door in the same place and you tag it again by hand, and lose where the old tag stood and how it was set.

Now a tag that loses its element takes the one of the same kind that is there: the one at its leader's end, else the one at the point it named. A door swapped for another keeps its tag, with its type, its orientation and its place.

![A door swapped for a wider one keeps its tag](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tags/rehost.png)

## What it does

- The same when the element comes later: while the delete can still be undone, another of its kind drawn there gets the tag back.
- Pasting a tag alone lands it on the element of its kind that is there, or says why it can't.
- A tag you delete yourself stays deleted, and an element that has a tag in that view keeps its own.
- Nothing of this is in the file: what a delete took is held with its undo step.

## Not in this PR

A tag never moves to an element of another kind or another level.

## Tests

Run on the top of the stack (the joined windows branch), which holds all of these slices:

- Engine: 4,951 passed, none failed, and 322 longer whole-program tests passed. The sweep of bad input over every command passed too.
- Desktop: 3,139 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Two small fixes to material tags came after the full engine run. The 52 tests of material tags, joined windows and wall layers passed with them.
- This branch alone: 152 engine tests of tags, rooms, text and translations passed, none failed, and the desktop and its tests build.
- Clippy, formatting and the translation check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
