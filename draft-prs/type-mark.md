<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1042.** The diff here includes the commits under it until they merge.

## In short

Drawings name wall, floor and window types by a short mark: W1, F2, A. There was no field for it, so each project had to make its own.

Now any type can take a Type Mark, and tags and schedules can show it. The field is made in a project the first time a type is given a mark, so a project that uses none holds nothing for it. If a project already has its own Type Mark, that one is used.

Tags on things that have no type no longer read "?": a stair says its risers, a ramp its slope, terrain and property lines their name.

## Good to know

You can rename the field or delete it. A command that says "Type Mark" still finds it after a rename.

## Tests

Run on the top of the stack (the leaders branch), which holds all of these slices:

- Desktop: 3,119 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Core (library tests, but the hostile sweep): 4,929 passed, 1 failed, for missing Ukrainian words. The words are in and that test passes since; only catalogs changed after that run.
- The hostile sweep (`hostile_params_never_panic_or_break_the_model`), run in 16 parts on the same stack: all 16 passed.
- On this branch by itself: clippy with Rust 1.100, `cargo fmt --check`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
