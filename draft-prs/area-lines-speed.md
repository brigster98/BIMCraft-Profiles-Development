<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1058.** The diff here includes its commits until it merges. The last two commits are this PR's.

## In short

With #1058, area lines follow the wall they came from. On a large house, though, moving an outside wall with area lines on it took about a quarter of a second, long enough to notice.

This makes that move check and rebuild only what it changed. The same move now takes about 55 ms.

Nothing else changes: the lines, areas and square footage come out the same as before.

## Measured

One outside wall moved in a large house, timed per command through the MCP server, in a development build:

| | Before | After |
|---|---|---|
| Outside wall with area lines on it | about 250 ms | about 55 ms |
| Wall with no area lines | about 20 ms | about 20 ms |

## What changed

- **The check after the command.** Following the wall left the engine unable to tell what had changed, so it checked the whole project. That was about two thirds of the time. It now checks only what the command changed.
- **The building's outline** was worked out five times in one move. It is now kept with the model's other derived data, for each level and cut height, and worked out again only when something it depends on changes.
- **The walls' index and heights** are kept when only area lines and areas change, since those move no wall.

## Tests

- A new test moves a wall that lines follow, among 1,500 other area lines, and fails if the engine goes back to checking the whole project.
- In test builds, following asserts that it changes nothing but area lines and areas, and the kept outline is compared with one worked out afresh.
- On this tip: engine 4,890 passed, the hostile-parameter sweep 8 of 8 parts, integration tests 389 passed, Rust 1.100 clippy, `cargo fmt --check` and `cargo i18n check` clean.
- Desktop: 3,143 passed on the commit before this tip, which differs only in test code, a comment and the catalogs' line numbers. One graphics-card test, `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, fails on the machine used, which has no graphics card. It fails there on main too.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7YYTN3Q2q5boa6e18
