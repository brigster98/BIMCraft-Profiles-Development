<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1045 (tag leaders).** The diff here includes the commits under it until they merge.

## In short

A text note's leader always ends in one filled arrow at one size. Tags and spot coordinates can already end in an arrow, an open arrow, a dot, an open circle or nothing, so notes and tags on the same sheet can't be made to match.

Now a text type says how its notes' leaders end, and how big the end is, from the same list. It is one list in the code, read by notes, tags and spot coordinates, so an arrowhead added to it is there for all three.

Notes keep the arrow they have until someone picks another.

![The six ends a note's leader can have](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/note-arrowheads/note-arrowheads.png)

![Leader Arrowhead in a text type's properties](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/note-arrowheads/text-type-list-rev-light.png)

## What it does

- `leader_arrowhead` and `arrowhead_size` (mm on paper, 0 to 50) on `text_type`, and the two rows in Type Properties and the Text Types dialog. The size is hidden when the end is None.
- They apply to straight, two-segment and curved leaders.
- The arrow notes had is wider for its length than the list's filled arrow, so it joins the list as `filled_wide` ("Arrow Filled Wide"). It is the default for text types at its old 2 mm, and tags and spot coordinates can pick it too. Their own defaults don't change.
- A text type that keeps the default writes nothing extra to the file.

## Not in this PR

Dimensions and stair arrows keep their own lists.

## Tests

Run on this branch, on top of tag leaders 51ccc668, except the core tests:

- Core library tests: 4,927 passed, on top of tag leaders e558d50e. Since then only three lines of core code have changed, and they come from #1045.
- Desktop: 3,122 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Clippy with Rust 1.100, `cargo fmt --check` and the translation catalogs' check.

Run on an earlier commit, before a one-line change to how tag types are written: the hostile sweep (`hostile_params_never_panic_or_break_the_model`, in 4 parts), the long random-edit tests and every other test binary in the workspace. All passed but `landscape_is_the_default_and_portrait_swaps_the_paper`, which that one line fixed and which passes here.

40 notes, in a plan at two scales and on a sheet, were drawn before and after: no pixel differs.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5M1NAUKemxhnWJcET
