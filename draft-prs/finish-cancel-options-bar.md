<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

While you sketch a floor, a roof or another outline, the two buttons that end the sketch, Finish Edit Mode and Cancel Edit Mode, sit in the Tools palette under the Draw and Modify lists. Those lists are long and differ by what is sketched, so the two buttons move, often below the fold, and a new user can't find the way out (reported on Discord).

This puts a Finish and a Cancel button at the start of the Options Bar, over the view, whenever a sketch or a toposolid's points are open in the Tools palette's layout. They are always in the same place, in green and red.

The ribbon layout keeps its pair at the ribbon's right end. The Options Bar shows its own pair there only while the ribbon doesn't: with another tab open, or the ribbon folded away.

![Finish and Cancel at the start of the Options Bar while a floor is sketched](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/finish-cancel/floor-tools-light.png)

![The ribbon layout with another tab open](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/finish-cancel/floor-ribbon-dark.png)

## What changed

- `BimApp::mode_chips` (`sketch.rs`), called first in `options()`: the two buttons, calling the same `finish_sketch` and `cancel_sketch` (or the toposolid points' pair) as the Mode panel, which keeps its own.
- `BimApp::mode_shown`: the pass in which the ribbon drew its Mode panel, so the bar knows whether its own pair is wanted.
- The bar's buttons are named "Finish Sketch" and "Cancel Sketch" for screen readers, apart from the Mode panel's.
- `docs/areas/desktop.md` says so.

## Not in this PR

- Edit Group and the Family Editor's sketches keep their buttons where they are. The same treatment can follow.
- The project's tools staying visible on a family tab is a separate fix by someone else.
- #960 rearranges the same Mode panel. Whichever lands second has one small conflict in `sketch.rs`.

## Tests

- `finish_and_cancel_start_the_options_bar_where_the_ribbon_does_not_show_them`: the same place for a floor and a ceiling in the Tools layout, Cancel ends the sketch, and under the ribbon no second pair until another tab is opened.
- The desktop's sketch, contour, toposolid, title bar and smallest window tests: 130 passed.
- `cargo fmt --check`, clippy on Rust 1.100 and `cargo i18n check`: clean.
- The whole desktop suite: 3,110 passed, 18 ignored, 1 failed: `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, on a software graphics driver with no card, where it fails on `main` too. The engine is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8ieSYfB2DjMgKAkBd
