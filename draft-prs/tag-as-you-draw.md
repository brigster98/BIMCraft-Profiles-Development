<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1081.** The diff here includes the commits under it until they merge.

## In short

You draw forty doors, then remember to tag them, then add three more and forget those.

Now a plan can tag chosen kinds as you draw them: tick Doors and each new door has its tag. It is off by default. A view template can hold the ticks for all its plans.

![The kinds a plan tags as you draw](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tags/tag-as-you-draw.png)

## What it does

- `tag_new` on a view's graphics or on a template: the kinds, each with a tag type or its kind's default.
- Ticking a kind tags what is there; unticking it takes away only the tags the view placed. A tag you moved or edited is yours and stays.
- Check Tags lists what such a plan still lacks, and Export and the Publisher say how many elements have no tag in any plan going out.
- After a command only what it changed is looked at, never the whole project.

## Not in this PR

Sections and elevations, and what comes in from another file, are not tagged this way.

## Tests

Run on the top of the stack (the joined windows branch), which holds all of these slices:

- Engine: 4,951 passed, none failed, and 322 longer whole-program tests passed. The sweep of bad input over every command passed too.
- Desktop: 3,139 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Two small fixes to material tags came after the full engine run. The 52 tests of material tags, joined windows and wall layers passed with them.
- This branch alone: 178 engine tests of tags, rooms, text and translations passed, none failed, and the desktop and its tests build.
- Clippy, formatting and the translation check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
