<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
## In short

A roof can already be run into another so that it ends where the two meet, as a cricket behind a chimney or a small cross gable does. Only a command could do it: nothing in the window offered it. And a section drawn exactly along a gable roof's ridge showed no cut roof at all.

This PR puts Join Roofs and Unjoin Roofs on the ribbon. Select a roof, press Join Roofs, and click the roof it runs into. A section on a ridge now cuts the roof as one beside it does.

So a cricket is just a small gable roof, drawn with the roof tool and joined to the big one, and the section through it reads right.

## What it changes

- **Join Roofs** and **Unjoin Roofs**, in a Modify Roof panel when a roof is selected. They work in a plan (click the other roof's edge or anywhere over it) and in the 3D view. Only a roof that can be joined lights under the cursor; a click on another says why it can't. Greyed, they say why: with several roofs selected, or with the roof others run into, where Unjoin Roofs names the roof to select.
- `Model::roof_join_refusal` holds those reasons: not a roof, the roof itself, the other roof runs into a third one, another roof already runs into this one, or one that lies nowhere over it in plan.
- **A section on a ridge**: the line ran along the face two of the roof's pieces share and crossed neither, so nothing was cut. `view3d::seam_cuts` gives what both pieces have there, and a line a hair off the ridge is still cut once. A section on a window's jamb now cuts the wall too.
- The join itself is the `join` a roof already has. The file format doesn't change.

## Tests

On the final commit (12af89b8): 4,892 engine library tests and 322 engine integration tests passed with none failed, and the hostile-input sweep passed; 737 tests of the other crates passed; 3,112 desktop tests passed and one failed. That one is `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which needs a real graphics card and fails the same way on main on this machine, which draws in software. Rust 1.100 clippy, `cargo fmt` and `cargo i18n check` are clean.

New: `a_section_right_on_a_ridge_cuts_the_roof_there`, `a_section_a_hair_off_a_ridge_cuts_the_roof_once` (square and turned roofs, and a window's jamb), `a_roof_says_which_roofs_it_can_run_into`, and the window's own tests for joining in a plan and in 3D.

## Pictures

![Join Roofs, picking the roof to run into](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/roofs/join-roofs-pick.png)

The small roof is selected and Join Roofs is on: the big roof lights under the cursor.

![The small roof joined](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/roofs/join-roofs-joined.png)

Joined: the small roof ends where it meets the big one's slope.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8zfbu1qapduRA8Wed
