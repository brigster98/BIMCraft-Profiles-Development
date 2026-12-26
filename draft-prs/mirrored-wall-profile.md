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

525 core tests on sheets, title blocks, walls, profiles, mirroring and flipping pass with it. `cargo fmt --check` passes. **Still running:** the full test suites of the core and the desktop, on this branch.

It also carries #1122's one commit, so the checks can run.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF68dWHg6HDRHjkH64J
