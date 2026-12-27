<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Mirroring a wall whose top isn't level (a gable end, a stepped garden wall) moved the wall but left its shape the wrong way round: a wall high on the left came out high on the left again, where a mirror image is high on the right. Openings cut in the profile landed at the wrong end too.

After this PR the mirrored wall's shape is the true mirror image, with Mirror and with mirrored groups.

The payoff: half a house can be drawn and mirrored without redrawing each gable.

Fixes #1165.

## The cause

A mirrored wall runs back the other way, so its start and end trade places. Its profile is measured along the wall from its start, and those distances were kept as they were. Doors, windows and wall sweeps were already turned round; the profile was missed.

## What it changes

`transform`'s wall arm in `commands.rs`: a mirrored wall's profile is measured from its other end, holes included, each loop still running round the way it did.

## Before and after

The same wall, 4 m high at one end and 2 m at the other, mirrored. The original is on the right, its mirror image on the left.

![Before: both walls slope the same way. After: the copy is a mirror image](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/bug-hunt-fixes/mirrored-wall.png)

## Tests

- `wall_sweep_tests::a_mirrored_walls_profile_is_the_mirror_image_of_it`: the copy's corners in 3D are the mirror image of the original's, the hole included, and a wall mirrored twice is the wall it was. On main the same steps leave the copy sloping the same way as the original.

Before main was merged in, the full workspace test suite passed with this fix and a few of my other small ones applied together (9,071 tests, and all of the every-command sweep), but for one desktop test, `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on main too. With main at e81377e0 merged in, 988 core tests on walls, profiles, sweeps, groups and mirroring pass (one slow sample tower test left out), with `cargo fmt --check` and the core's clippy.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF68dWHg6HDRHjkH64J
