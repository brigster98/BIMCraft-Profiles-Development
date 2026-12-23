<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #970, #1031 and #941.** The diff here includes their commits until they merge.

## In short

Today a fascia runs only along a roof's level eaves. A gable's sloping edge is refused, so a house with a gable has trim on two sides and bare roof edges on the other two.

With this change one click on a gable places the boards up both slopes. They meet at the peak, and their lower ends can be cut vertical, horizontal or perpendicular to the slope.

The same fascia can also turn the corner. It can follow the level part under a two-cut roof before it climbs, return level to the wall as on a half dormer, or land on a small roof across the gable's foot to make a pediment.

## Pictures

![The three end cuts](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/gable-fascias/three-end-cuts.png)

*The three end cuts at the foot of a gable: vertical, horizontal, perpendicular*

![Round the corner, a level return and a pediment](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/gable-fascias/level-pieces.png)

*The same fascia round the corner of a two-cut roof, returned level to the wall, and landing on a low roof as a pediment*

![A gable's fascia selected](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/gable-fascias/end-cut-window.png)

*A gable's fascia selected: the End Cut panel on the ribbon, End Cut and Along a Gable in Properties*

## What changed

- `fascia` and `fascia_modify` take gable edges. `edges` can also be `"rakes"` (every gable) or `"all"` (eaves and gables).
- `rake_cut`: `vertical` (the default), `horizontal` or `perpendicular`. Vertical and perpendicular ends run on to cover the end of the eave's fascia. A horizontal end stops level, `rake_cut_offset` above or below where it would.
- A horizontal end finds the top of a low roof under it by itself, and the reply names that roof in `lands_on`. It follows when either roof changes.
- On a roof with a two cut, the board runs level under the foot first, mitred with the eave's fascia, and then turns up.
- `gable: return` runs no board up the gable. The eave's fascia turns the corner and runs level to the wall behind, or for `return_length` if one is given. It follows the wall.
- The profile is held square to the slope, so a 1x8 keeps its depth. Two boards of different pitches meet at the peak on the line halfway between them.
- `length` counts each board from cut to cut along the slope.
- In the window, a gable's two slopes light together under the cursor. The Options Bar has Along a gable, the ribbon has an End Cut panel, and Properties has End Cut, End Cut Offset, Along a Gable and Return Length. The six icons are drawn for this.
- Neighbouring eaves now hang from the same edge of the roof, so their fascias meet at the corner on a thick roof.
- Pressing Delete twice on a fascia or a wall sweep no longer deletes the roof or wall under it.

A piece that is too short for its joints is left out and the reply says so. It is never an error, so the order of the clicks doesn't matter.

Left out: fascias on roofs by extrusion and on shaped flat roofs.

New code: `crates/core/src/fascia/rake.rs` and `fascia/level.rs`. The write-up is in `docs/areas/levels-walls-roofs.md`.

## Tests

- New tests are in `fascia_rake_tests.rs`, `fascia_level_tests.rs` and the desktop's `tests/fascia.rs`.
- At d1020f81, before #941 was merged in: 4,965 core library tests and 322 in `crates/core/tests` pass, and so does the hostile-input sweep over every command. In the desktop, 3,123 pass, and the 7 that need a graphics adapter pass with a software one.
- The merge with #941 changes only the fascia's Properties panel. At 64260d5b, the desktop tests for fascias, roofs, sweeps and Properties pass, Rust 1.100 clippy is clean on the workspace, and `cargo i18n check` passes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7qmYLsCy1T6D5XKvz
