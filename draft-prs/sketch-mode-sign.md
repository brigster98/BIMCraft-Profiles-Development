<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

While a floor, a roof or another outline is being sketched, the only sign of it is the green tab's name. Look away, or open another tab, and nothing says the model is waiting for Finish or Cancel; clicks then do something other than expected.

This adds three quiet signs while such a mode is open. The ribbon's ground takes a little of the tab's green. A thin green frame runs round the drawing area. The mode's name stands in the view's lower left corner, above the view's own name.

It covers the modes that have to be finished or cancelled: a sketch, a toposolid's points, a ceiling's slopes and a dormer cut. Edit Group keeps the thicker frame and banner it already has. The Tools palette's layout has no ribbon, so it gets the frame and the name.

![Light: the ribbon muted green, the frame and the name](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sketch-mode-sign/floor-sketch-ribbon-light.png)

![The plain black look](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sketch-mode-sign/floor-sketch-ribbon-black.png)

![The Tools palette's layout, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sketch-mode-sign/floor-sketch-tools-dark.png)

## What changed

- `mode_sign.rs`, a new module of the window. `BimApp::mode_sign` names the open mode as its tab does after "Modify | ", or nothing.
- `muted`: the ribbon card's fill with a share of the palette's `context` green over it, 9 parts in a hundred in a light look and half that in a dark one, where a green ground under light lettering tires. On the plain black look's black panels the share can't be seen, so black takes a least rise instead.
- `mode_frame`, drawn after the view's other frames: a 2 px stroke in `context` inside the view's rectangle, and the name on a small `context` tag in `on_context` lettering, one line above the plan's own corner name. Painted only: the tab and the Options Bar already name the mode for a screen reader.
- `docs/areas/desktop.md` and `crates/ui-egui/CLAUDE.md` say so. No new words to translate, no engine change.

## Tests

- `tests/mode_sign.rs`, 4 tests: a floor's sketch is named and Cancel takes the sign away; a placing tool is no mode; the muted green's numbers in light, dark and on black; and, from the rendered window, the ribbon's ground turns towards green and the view's edge to the tab's green.
- `cargo fmt --check` and clippy on Rust 1.100: clean.
- The whole desktop suite: 4,062 passed, 1 failed: `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, on a software graphics driver with no card, where it fails on `main` too. (`a_software_card_is_one_test_s_until_its_thread_ends_and_a_real_one_is_shared` failed once while another build ran beside it and passes alone.)

The full CI passed on every Linux and Windows job at af5b7bcd, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52377601080). It doesn't show green because one of its macOS jobs never got a machine; the other passed. Main (#1279) has been merged in since; [a full run on it](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fon-1279) is going.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8ieSYfB2DjMgKAkBd
