<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #972 and #996.** The diff here includes their commits until they merge.

## In short

Today a railing's posts and balusters can only be plain square or round sticks. Most houses have turned balusters, and newels with a block, a turning and a cap.

This PR lets a post or a baluster take its shape from a family. You draw one baluster in the Family Editor, and the railing stands it on every tread and stretches only the part you said may stretch, so the turning always keeps its shape. Balusters can also be set as so many per tread, two or three on each step, the way a stair builder lays them out.

The payoff: a traditional stair is a railing type now, not a pile of hand-placed parts. Change the family and every baluster follows.

## Pictures

![A stair with turned balusters, two on each tread, and turned newels](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/balusters-stair.png)

Two turned balusters to a tread. The turnings are all alike, and the square top of each takes up the difference in height.

![Edit Railing with a baluster family picked](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/balusters-edit-railing.png)

Edit Railing: Rectangle and Circle stay in the Shape list, with the families under them.

## What changes

- **A family category, Balusters and Newels** (`baluster`). It is never placed on its own. New Family starts one as a square base, a turning and a square top.
- **`PostPart.family`** (`{family, type}`). The upright stands on the family's origin, its x along the railing, and the railing sets the family's `Height` parameter to the height each one has there. The family's own formulas say what stretches. `start_family` and `end_family` give the first and the last newel a family of their own.
- **`PostPart.per_tread`**: this many balusters on each tread, evenly along the flight, the first one's face over the riser's. On landings and off the stair they keep their spacing. In Edit Railing it is one choice, Space by: Distance, Number per tread, or One in each bay.
- **Newels at a landing** stand under the rail's corners. A baluster that would touch one, or stand crowded against it, is left out.
- **On a slope** an upright goes up to the highest point of the rail over it, so neither side leaves a gap.
- **What doesn't fit is said**, in the reply's `warnings`: a height the family can't be built at (that one is drawn plain), a family with no `Height`, or a top that may come out through a steep rail.
- **IFC** has each upright in its real shape. Each height is built once.
- **What is kept**: an upright's shape is built once for each height and kept until the families change, and the 3D scene holds the result, so turning the camera or editing something else builds none again.
- A baluster given a height of its own that its family can't be built at is drawn plain too, and the reply says so.
- Renaming, Purge, `delete_type` and Undo follow the family as they do a rail's profile. `FORMAT` stays 22, with a note in `model.rs`. A project that holds a baluster family doesn't open in a build without this category, as with any new category.

## Tests

New, in `railing_family_tests.rs` and `railings.rs`: a turned baluster keeps its turning while its top block takes up the height; no gap under a sloped rail; every form is a closed mesh, built once for each height; a height given by hand; what doesn't fit is said; so many to a tread; newels at a landing under the rail's corners with no baluster crowded against them; the first and last newel; renames, edits and undo; IFC with the turned shape. In the desktop: Edit Railing picks a family, Space by shows its own rows, and New Family starts a baluster.

At this branch's tip, on Linux:

- `cargo test -p bimcraft-core --lib`: 4,924 passed, 18 ignored, none failed. The hostile-parameters sweep was left to CI.
- `cargo test -p bimcraft-core -p bimcraft-cli --test "*"`: 328 passed, 1 ignored.
- `cargo test -p bimcraft-ui-egui --lib`: 3,114 passed, 17 ignored, 1 failed: `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, on a software graphics adapter. It fails the same way on `main`.
- `cargo fmt --check`, clippy (core, desktop and CLI, `-D warnings`, less two lints that `main` has too on this toolchain) and `cargo i18n check`: clean.

## Left for later

- A true cut where a wide newel meets a steep rail.
- How a rail crosses a landing is as it was. That is its own change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
