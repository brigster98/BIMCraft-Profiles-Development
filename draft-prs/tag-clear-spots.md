<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1080.** The diff here includes the commits under it until they merge.

## In short

Tag a whole plan and the tags land on dimensions, notes and each other, and you spend the next hour pushing them apart.

Now a new tag whose place is taken steps to the first clear spot beside what it names. A wall's tag slides along its wall and makes way for a door's. A tag someone placed by hand is never moved unless you select it and ask. Check Tags lists, before you print, what still needs a look.

![Check Tags lists what needs a look](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tags/check-tags.png)

## What it does

- `tag_arrange` (Arrange Tags) gives tags of a type clear spots: all of a plan, or those selected.
- `tag_check` (Check Tags) lists tags over other words, tags that say nothing, tags the crop cuts, leaders that end off their element, elements without a tag where others of their kind have one, and elements tagged twice.
- A tag with nothing to say is blank on a sheet and `?` in its view.
- Only the drawing near the tags is looked at, so tagging one door doesn't draw the whole plan.

## Not in this PR

Walls and other linework count as clear: only words, symbols and openings push a tag away.

## Tests

Run on the top of the stack (the joined windows branch), which holds all of these slices:

- Engine: 4,951 passed, none failed, and 322 longer whole-program tests passed. The sweep of bad input over every command passed too.
- Desktop: 3,139 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Two small fixes to material tags came after the full engine run. The 52 tests of material tags, joined windows and wall layers passed with them.
- This branch alone: 164 engine tests of tags, rooms, text and translations passed, none failed, and the desktop and its tests build.
- Clippy, formatting and the translation check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
