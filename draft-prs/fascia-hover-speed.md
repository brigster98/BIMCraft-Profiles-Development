<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1065.** The diff here includes its commits until it merges.

## In short

With fascias on gables (#1065), pointing at a roof with the Fascia tool in 3D worked out the edges of every roof in the project again on each frame. On a house with many roofs the view lagged behind the mouse.

With this change those edges are kept and worked out again only after an edit. Editing a wall or a low roof also redraws only the fascias near it, not every fascia that ends on a wall or a lower roof.

On a house with 21 roofs, a frame while pointing at roofs takes about 16 ms instead of 24, the same as the Window tool.

## What changed

- `Derived::fascia_lines` keeps, roof by roof, the lines a fascia can hang from. Any edit clears them; turning the camera or moving the mouse doesn't.
- `fascias_near` (`view3d/update.rs`) picks the roofs to make again after an edit: those a changed wall or low roof is near, or was near before the edit. A roof on a moved level, or against a changed roof, counts too.
- Nothing is drawn, picked or stored differently.

## Measured

Pointing across the 3D view with the Fascia tool, on a house with 21 roofs, all with gables. It is a test build without a graphics card, with before and after runs alternating:

| | Before | After |
|---|---|---|
| Fascia tool, median frame | 23.5 and 24.4 ms | 16.1 and 16.1 ms |
| Window tool, for comparison | 15.8 and 16.4 ms | 16.5 and 15.7 ms |

A third pair ran while the machine was slower: 36.5 ms before, 26.2 after. The first frame after an edit still works the lines out once, about 8 ms. The redraw after an edit wasn't timed; tests check which roofs it makes again.

## Tests

- New: pointing at gabled roofs works their lines out once until an edit, and an edit makes again only the roofs near it.
- Passed on this tip: all 4,967 core library tests that run by default and all 322 in `crates/core/tests`, clippy on Rust 1.100, `cargo fmt --check` and `cargo i18n check`.
- In the window, 3,129 pass and one fails: `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`. This machine has only a software graphics driver, and a build from before the change fails that test the same way.
- The hostile-input sweep over every command passes, all 12 parts.
- Clippy on Rust 1.101, released 2026-12-24, flags nothing in the lines this adds.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7qmYLsCy1T6D5XKvz
