<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A tag set to follow its element turns with the wall it is in. On walls that stand straight up the page, a tiny difference in angle decided whether it read from the bottom up or from the top down, so two doors on the same side of a house could read opposite ways.

Now a tag within one degree of vertical always reads from the bottom up. Nothing else changes.

## Tests

A new core test turns a wall a little to each side of vertical and checks that its tag reads from the bottom up. The full suites, the hostile sweep apart, ran on the stack that holds this commit: core 4,929 passed and one failed for missing Ukrainian words of a later slice, fixed since; desktop 3,119 passed and one failed, `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too. The hostile sweep, run in 16 parts on the same stack, passed in all 16.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
