<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1044.** The diff here includes the commits under it until they merge.

## In short

A tag's leader is a straight line from the tag to the middle of what it names. On a busy plan it runs across other things, and there is no way to steer it.

Now you can bend it, end it anywhere, and choose which side of the words it leaves from, by dragging three grips. The tag's type says how it ends: a filled or open arrow, a dot, an open circle, or nothing. Nothing is the default, and a straight leader stays the default, so existing plans look the same.

![The five leader ends](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tag-leaders/leader-ends.png)

## What it does

- `leader_bend`, `leader_end` and `leader_side` on a tag, by `modify` or by the grips. The bend and the end are measured from the element, so they go with it when it moves and stay when only the tag is dragged.
- `leader_arrowhead` and `arrowhead_size` on a tag type, drawn as the spot coordinates' arrowheads are.
- Dropped back on the straight line, the bend lets go; dropped back on its point, the end attaches again. Straighten Leader, Reattach Leader and Put Tag Back are in the right-click menu.
- While a tag is dragged, the picture shows the leader as the drop leaves it. Esc on a grip lets it go and keeps the tag selected.

## Not in this PR

One bend, not a list. When a door is turned or mirrored by itself, a free end keeps its offset and does not turn with it.

## Tests

Run on the top of the stack (the leaders branch), which holds all of these slices:

- Desktop: 3,119 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Core (library tests, but the hostile sweep): 4,929 passed, 1 failed, for missing Ukrainian words. The words are in and that test passes since; only catalogs changed after that run.
- Core (the test files in `crates/core/tests`): 322 passed. One of them, `sheet_orientation`, failed at first, because the starter tag types wrote `"orientation": "horizontal"` into every new project; a type that starts level now leaves it out.
- `cargo clippy --workspace --all-targets` on Rust 1.100: clean.
- The hostile sweep (`hostile_params_never_panic_or_break_the_model`), run in 16 parts on the same stack: all 16 passed.
- On this branch by itself: clippy with Rust 1.100, `cargo fmt --check`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
