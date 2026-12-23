<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #972, #996 and #1076.** The diff here includes their commits until they merge.

## In short

Today a stair carried on stringers has a closed board down both sides, with the treads stopped between them. The stair in most front halls is open on the room's side: the stringer is cut to the steps, and each tread runs out over it.

This PR lets each side of a stair be closed, open or without a stringer. On an open side the tread's rounded edge turns the corner and runs back along the tread's end, with the small cove moulding under it doing the same. The edge and the cove can each be drawn by a profile family and have a material of its own, so an oak nosing can sit over a painted cove.

The payoff: a traditional open stair comes from a stair type, right in 3D, in section and in IFC, without modelling each tread end by hand.

## Pictures

![An L-shaped stair, open on the room's side](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/open-stair.png)

Open on the room's side, closed on the wall's.

![The nosing and the cove returned round the tread's end](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/open-returns.png)

An oak nosing and a painted cove, each drawn by a profile and mitred round the tread's end.

## What changes

- **`left_stringer` and `right_stringer`** on a stair type: `closed`, `open` or `none`. Left and right are as you walk up. `swap_stringers` on a stair has them the other way round, so one type does for both hands, and a mirrored or flipped stair keeps the side that was open.
- **`nosing_return` and `nosing_cove`**: how far a tread stands out past an open side, and the size of the cove under it. Both go round the tread's end and back past the riser.
- **`nosing_profile` and `cove_profile`** (`{family, type}`): profile families in place of the plain shapes, their origin on the riser's face. A `Thickness` parameter in the nosing's family is set to the tread's, so one profile does for every stair type.
- **`nosing_material` and `cove_material`**. In section and in IFC each is a piece of its own.
- **Landings**: the nosing and the cove go on round a landing's open edge, as far as the next flight.
- **Flights that overlap are said**: when two flights of one stair run into each other, or one passes over the other with less than the headroom, the stair says by how much, in Properties, at the cursor while you draw, and in the command's `warnings`.
- **What is kept**: a stair's treads, nosings, coves and cut stringers are kept until that stair, its type, its storeys or a profile it names changes. Turning the camera, drawing a section again, snapping over a stair or editing another one makes none again, and a test counts it.
- In the desktop: Left Side, Right Side, Tread Return and Cove Under Nosing in Edit Type, and Swap Stringer Sides in Properties.
- A stair with closed sides and square treads is as it was, and a test holds it to that. One thing looks different on old stairs: `finish_profile` now also shapes a free-standing tread that has no finish, which it left square before.
- `FORMAT` stays 22, with notes in `model.rs`.

## Tests

At this branch's tip, on Linux:

- `cargo test -p bimcraft-core --lib`: 4,949 passed, 18 ignored, none failed. The hostile-parameters sweep, run on its own in four shards, passed.
- `cargo test -p bimcraft-core -p bimcraft-cli --test "*"`: 328 passed, 1 ignored.
- `cargo test -p bimcraft-ui-egui --lib`: 3,116 passed, 17 ignored, 1 failed: `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, on a software graphics adapter. It fails the same way on `main`.
- `cargo fmt --check`, clippy (core, desktop and CLI, `-D warnings`, Rust 1.97, less two lints that `main` has too on that toolchain) and `cargo i18n check`: clean.

## Left for later

- Curved flights and winders can be open, but their tread ends finish flush, with no return yet. The stair says so.
- The two profiles and their materials are set by the `type` command for now. Their lists in Edit Type come with a family picker shared with other tools, in a later PR.
- How a rail crosses a landing is as it was. That is its own change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
