<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1010 and #1041.** The diff here includes their commits until they merge.

## In short

A door or window made as a family has values of its own, such as a rough opening or a glass size. A schedule could not list them, so people retyped them.

Now door and window schedules list their families' own parameters, and tags can show them. A size can also be written the way framers say it: 3⁰5⁰ for 3'-0" by 5'-0", with the inches small and raised.

## Not in this PR

A new project parameter can't take the name of one a door or window family already has; it is refused, saying which.

## Tests

Run on the top of the stack (the leaders branch), which holds all of these slices:

- Desktop: 3,119 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Core (library tests, but the hostile sweep): 4,929 passed, 1 failed, for missing Ukrainian words. The words are in and that test passes since; only catalogs changed after that run.
- The hostile sweep (`hostile_params_never_panic_or_break_the_model`), run in 16 parts on the same stack: all 16 passed.
- On this branch by itself: clippy with Rust 1.100, `cargo fmt --check`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
