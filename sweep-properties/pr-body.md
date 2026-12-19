<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Once a wall sweep (a moulding or band running along a wall) was placed in #910, you couldn't change it: picking it showed the wall's properties, and moving the cursor over it lit up the whole wall. A sweep could also be left floating in the air if its wall was lowered.

This PR makes a placed sweep its own thing, as it is in Revit. Hovering lights only the sweep, clicking it shows the sweep's own properties (its profile, height, offset, comments, mark), and changing one is a single undo step. A sweep that would miss its wall is refused or simply not built until the wall reaches it again.

The payoff: you can place a cornice, then adjust it in place instead of deleting and redrawing it, and the model never shows trim hanging in mid-air.

Follow-up to #910, which is already in main. This adds what a review found was missing once a sweep is placed: you couldn't edit it, hovering it lit its whole wall, a sweep could float off its wall, and two layout problems in the BIMCraft layout.

## Editing a placed sweep

- New command `wall_sweep_set {wall, sweep, profile?, type?, face?, height?, offset?, flip?, material?, along?, comments?, mark?}` changes a placed sweep, like Revit's Wall Sweeps properties: Offset From Wall is `offset`, and Offset From Level is `height` (`along` for a vertical sweep). Keys you leave out stay as they are, and the sweep keeps its id and GUID. A call that changes nothing, or only gives nulls, is refused.
- A sweep now has its own `comments` and `mark` (Identity Data), capped at 256 bytes like other text. Both are left out of the file when empty, so older files read unchanged.
- **Desktop:** when a sweep is selected, Properties (or the Inspector) shows the sweep, not its wall, laid out as Revit's Wall Sweeps panel: a type selector reading Wall Sweep over "Family : Type", "Wall Sweeps (1)" with Edit Type (opens the profile family's type), then Constraints (Offset From Wall, Level, Offset From Level, or Distance Along Wall for a vertical sweep), Dimensions (Length, read-only), Identity Data (Comments, Mark), Phasing (the wall's, read-only) and Other (Face, Flip, Material, where By Wall uses the wall's look). Each change is one `wall_sweep_set`, so one undo step. The panel stays up while Modify Returns or Add/Remove Walls is working on the sweep.

## Hover and Tab

- In Modify, the cursor over a sweep lights the sweep alone, not its whole wall, as in Revit. Tab passes on to the wall, and a click then selects the wall.
- The hover and selection overlays are drawn as one mesh, capped at the sweep's triangle limit and clipped to the view, so a sweep seen edge-on or close up can't hand the painter huge or non-finite vertices.

## Sweeps never float

- `wall_sweep` and `wall_sweep_set` refuse a horizontal sweep whose profile misses the wall's height entirely, either above its top or below its base (`sweeps::on_wall`). A cornice sitting on the top, or a band hanging under the base, still counts as on the wall.
- If a wall is lowered later, a sweep it no longer reaches isn't built, the same way a wall shortened under its sweep's offsets already works. A neighbouring wall's sweep no longer mitres toward it and stops square instead (`meeting` and `sweep_ends::ends` skip it). Raise the wall again and the sweep comes back.

## Layout

- Modify Returns' Return Options (Straight Cut or Return, and the Angle) now sit in the Options Bar, as in Revit, in both layouts. Before, the BIMCraft layout put them at the bottom of the Tools palette, where a short window hid the Angle.
- In the 3D view, the view house and the navigation bar now drop below the Options Bar when a long bar would reach over the house (`nav_corner`). Place Wall Sweep's bar did this at 1280 px wide.

## Screenshots

All rendered by the app itself without a graphics card (the ignored test `sweep_looks`).

A selected sweep's own Properties, laid out as Revit's Wall Sweeps panel:

![A selected sweep's own Properties, Wall Sweeps](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sweep-properties/01-wall-sweeps-properties.png?v=2)

Modify Returns with its Return Options in the Options Bar (Revit-style layout):

![Modify Returns with its Return Options in the Options Bar](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sweep-properties/02-return-options-rev.png?v=2)

The same in the BIMCraft layout, dark:

![The same in the BIMCraft layout, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sweep-properties/03-return-options-bimcraft-dark.png?v=2)

The BIMCraft layout's Inspector, dark, with Identity Data:

![The Inspector showing a sweep, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sweep-properties/05-inspector-bimcraft-dark.png?v=2)

Place Wall Sweep's Options Bar with the house moved below it:

![Place Wall Sweep's Options Bar with the house moved below it](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sweep-properties/04-house-under-options-bar.png)

## Tests

- `wall_sweep_tests.rs`: `wall_sweep_set` by index, id and GUID, with its refusals, and comments and mark with an over-long mark refused; a sweep that would float refused by both commands, and a lowered wall leaving its sweep unbuilt until it's raised again; a neighbour's end going square next to an unbuilt sweep. `sweep_payloads` feeds `wall_sweep_set` to `hostile_params_never_panic_or_break_the_model`.
- `tests/sweep_edit.rs`: hovering a sweep lights only the sweep and Tab goes on to the wall; a selected sweep's Properties (type selector, Level, Length, Comments, Mark, phases, Edit Type) changing it, one undo step each, with an impossible height refused and reported in the status bar; Return Options whole inside the Options Bar in a 560 px tall window in both layouts; and the house clear of a long Options Bar. That last test fails without the `nav_corner` change.

Checks on the branch (upstream main of 2026-12-19 plus these three commits): `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` are clean (apart from two lints that are already on main: railings/path.rs `manual_range_contains` and render.rs `drop_non_drop`). Desktop: 2,974 passed. The one failure, `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, fails only on the software Vulkan driver (lavapipe) in the cloud box; on an RTX 5060 Ti it passes, along with the other GPU tests, 692 `family_` tests and 33 `sweep` tests (run at the second commit; the last commit wasn't re-run on the card). Core: the wall sweep, language and `hostile_params_never_panic_or_break_the_model` tests (61) and all 321 tests in `crates/core/tests/` pass. The ignored `sweep_scene_timing` test puts three sweeps on each of 48 walls: a whole 3D scene goes from 2.4 ms to 18 ms, and the update after one edit from 0.4 ms to 1.8 ms.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7chymj6hWwrgiMgbg
