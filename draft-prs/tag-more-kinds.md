<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #PREVPR.** The diff here includes the commits under it until they merge.

## In short

Railings, masses and rebar have marks and types like anything else, but the Tag tool passes over them.

Now all three can be tagged, scheduled into a tag type and ticked to be tagged as they are drawn.

## What it does

- A railing's or a bar's tag points to the middle of its run, a mass's to a point inside its outline.
- Each has a kind of tag type of its own, with the fields its schedule has.

## Not in this PR

Shafts stay without tags: they have nothing to say.

## Tests

Run on the top of the stack (the joined windows branch), which holds all of these slices:

- Engine: 4,951 passed, none failed, and 322 longer whole-program tests passed. The sweep of bad input over every command passed too.
- Desktop: 3,139 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Two small fixes to material tags came after the full engine run. The 52 tests of material tags, joined windows and wall layers passed with them.
- This branch alone: 180 engine tests of tags, rooms, text and translations passed, none failed, and the desktop and its tests build.
- Clippy, formatting and the translation check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
