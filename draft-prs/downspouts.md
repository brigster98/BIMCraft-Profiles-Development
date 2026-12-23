<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #945** (gutters). Please take that one first. Its commits show here until it is merged.

## In short

With #945 a roof can carry a gutter, but the gutter's ends are open and nothing takes the water down. A new project also has no gutter to pick: you have to draw a profile family first.

This PR adds downspouts. Click a gutter in a 3D view and a pipe runs out of the trough, back to the wall behind it through two elbows, down the wall, and out at the foot. It also closes a gutter's free ends with end caps, and gives a new project 5 in and 6 in half round and K-style gutters to start with.

The payoff is an eave you can finish in a few clicks, and it keeps up with the house: move the wall or the roof and the downspouts follow.

## What it adds

- **`downspout {roof, at, type?, wall?, back?, level?, offset?, mark?}`** makes an element of its own, `Element::Downspout`, with an id and a GUID, hosted on the roof. It keeps its place along the eave, its wall, and its foot's level and offset. The rest is worked out whenever it is drawn, so it follows the gutter, the fascia, the roof and the wall.
- **How far back it runs** is worked out from the wall behind it, or 0 where there is none. Properties shows it filled in, as Distance Back from Gutter. Type a distance and it is kept, to line the pipe up with a porch's column for example. Clear it and it is worked out again. A distance that runs the pipe into its wall is allowed, and a note in the window says so.
- **Downspout types** (`types.downspout`): round or rectangular, a size and a material. A new project has Round 3 in.
- **What happens to it:** it goes when its gutter does, and the reply says so. It finds the wall behind it again when its own is gone, or runs straight down. A copy of the house takes its downspouts to the copied roof and wall. Two can't be placed in one spot.
- **Drawn** in 3D, plans and sections. It is a category with a schedule (type, level, length, mark) and exports to IFC as an IfcPipeSegment.
- **End caps:** a gutter's free ends are closed up to its front lip. Mitred corners stay open.
- **Starter gutters:** Half Round 5 in and 6 in, K-Style 5 in and 6 in. `gutter_starters` brings them into a project that has no gutter type, and so does the first click of Roof: Gutter there.
- **A placed gutter can be picked on its own** in a 3D view, with its Properties. Delete removes the gutter and not its roof.
- **The desktop:** Roof: Downspout, after Gutter. In a 3D view the line the pipe will run down lights where the cursor is on a gutter, and a click places it.
- **Docs:** `docs/areas/levels-walls-roofs.md`.

Left out: hangers and straps, conductor heads, sizing and slope checks, and drains past the foot. The elbows are 60°, or less where the pipe goes back only a little, and the pipe stands 25 mm off the wall.

## Screenshots

A half round gutter with its end cap, and a downspout back to the wall:

![Elbows](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/downspouts/elbows.png)

A downspout set back to a porch's column, where there is no wall:

![Porch](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/downspouts/porch.png)

A downspout selected, with its Properties:

![Properties](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/downspouts/properties.png)

## Tests

On ecc7c879. The one commit after it, a3362b7b, changes only a line of ROADMAP.md.

- Engine (`cargo test -p bimcraft-core --lib`): 4,937 passed, 0 failed, including `hostile_params_never_panic_or_break_the_model`.
- Desktop (`cargo test -p bimcraft-ui-egui --lib`): 3,117 passed. One fails here, `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, because the cloud machine has no real graphics card. It fails there on `main` too.
- `cargo fmt --check`, `cargo +1.100 clippy --workspace --all-targets -- -D warnings`, `cargo i18n check` and the `agent_docs` test are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5Mc5HTVYs6Ege3Lyg
