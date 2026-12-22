<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today a Generic Annotation with Scale with View off already draws at the building's size, so it can stand for a piece of construction such as a 2x6 block in a section. But nothing treats it as one. It can't stretch between two points, it has no draw order against the view's detail lines and masking regions, and there's no tool to place it.

This PR keeps one category, as discussed in #617: a detail item is simply a Generic Annotation with Scale with View off. On top of that it adds detail components. Annotate > Detail Component places one in plans, sections, elevations and callouts. A family can be line-based, placed by two clicks and stretched by an instance `Length`, with end grips. The view's detail elements can be stacked with Bring to Front and Send to Back (`arrange`), and detail items go in detail groups.

The payoff is that a section can be detailed as a block drawn once as a family, then placed, stretched and stacked over a masking region, instead of loose lines. It needs no new category, so the browser, Visibility/Graphics, filters and export stay as they are. Repeating detail components, nesting and schedules can build on it later.

Draft. As asked in review, it now stacks on #856, which stacks on #852, so it can't merge before them. Upstream main (77029ecb) is merged in as well. This PR's own changes are its commits up to 3ba62f8. The last three commits merge #856, fix the build after it (which includes porting #856's interface code to egui 0.38), and bring the tests and catalogs in line with #856 (format 24, sheets that take their paper from a title block). Later commits merge upstream main as it moves, and one keeps the ribbon's Mode panel (Finish and Cancel Edit Mode) whole when the tab runs out of room, which the merged Toposolid by Points needed.

## One category (`family.rs`, `family/options.rs`, `commands.rs`)

- No new family category. `Family::is_detail_item()` is a Generic Annotation with `scale_with_view` off, and that's all the detail tools ask. Visibility/Graphics, filters, IFC and export see it as a Generic Annotation, as they did before.
- `detail_component {family, type?, view, at, angle?, end?, params?}` places such a family in a plan, a section, an elevation or a callout, and refuses one that scales with the view (naming `annotation`). It reuses the `Annotation` instance, so move, rotate, mirror, copy, paste and detail groups all work on it. `annotation` still places it in a view as before.
- A sheet holds no detail item; detail components don't go on sheets, and symbols (Generic Annotations) do. The rule lives in the commands (`annotation`, `detail_component`, `copy`, `paste`, and turning Scale with View off for a family that stands on a sheet), not in `Model::check`, so an older file that already has one on a sheet still opens and edits. Generic Annotations that scale with the view go on sheets as before.

## Draw order (`draw_order.rs`, `arrange`)

- Detail lines, filled and masking regions, detail items, repeating details and detail groups each get an `order` in their view. `arrange {ids, to: front|back|forward|backward|n}` is Bring to Front, Send to Back, Bring Forward and Send Backward. A Generic Annotation that scales with the view stays on top, outside the order.
- A detail group sits in the stack as one element, and its members can't be arranged on their own. Copies and pastes go on top.
- The desktop puts Arrange on Modify when detail elements are selected.

## Line-based detail items (`family/options.rs`, `model.rs`)

- The family option `line_based`, only with Scale with View off, gives the family an instance `Length`. `Annotation.end` is its second point. `Length` is the distance between the two points, and the item turns with the line.
- Its two points are checked as a detail line's are (at least 1 mm apart, within the model's coordinates). Move, rotate, mirror, copy, paste and detail groups carry both ends.
- `line_based` can't be switched while the family has items placed. The refusal says what to do: delete them, or make a new family from the other template.
- Detail items can go in detail groups (`groups::kind_of`). Generic Annotations that scale with the view stay out of them, as before.

## The desktop

- Annotate > Detail > **Detail Component** places the detail item picked (the project's first by default).
- File > New > Family lists **Detail Items** and **Detail Item line based** under Generic Annotation. Each opens a Generic Annotation with Scale with View off. Line Based shows greyed in Family Category and Parameters, and Scale with View is greyed while Line Based is on.
- A line-based item takes two clicks, its start and its end. Between the clicks it shows stretched to the cursor, with its length beside it. Once selected it has end grips. All of this works in plans, sections, elevations and callouts. The section and elevation case needed a new `Tool::Component` arm in `section/tools.rs`, since the tool hadn't reached sections before.
- The Project Browser lists them under Families > Detail Items, and the Inspector counts them as Detail Items. Each family sits in exactly one folder (Detail Items or Generic Annotations), so nothing is listed twice. Properties shows `Length` greyed.

## Screenshots

Detail items in a plan (Rev ribbon layout, light; BIMCraft layout, dark):

![Detail items in a plan, light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/detail-items/detail-items-plan-rev-light.png)

![Detail items in a plan, dark](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/detail-items/detail-items-plan-bimcraft-dark.png)

Arrange on Modify:

![Arrange on Modify](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/detail-items/arrange-rev-light.png)

A line-based item being placed, then selected:

![Placing a line-based detail item](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/detail-items/line-based-placing-light.png)

![A selected line-based detail item](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/detail-items/line-based-selected-dark.png)

The other looks (dark, light, dark interface with a light canvas) are in [pr-assets/detail-items](https://github.com/brigster98/BIMCraft-Profiles-Development/tree/pr-assets/detail-items).

## Tests

Each slice was written test first, through commands, the plan's pixels and the window (egui_kittest):

- Core lib at the tip: 4,535 tests. A full run on the merge gave 4,522 passed and 13 failed, all from #856's changes (format 24, sheets by title block, annotations in detail groups, missing Ukrainian strings); each is fixed and passes in a rerun. The hostile-params sweep passes. Core integration tests (`--test '*'`) all pass.
- Desktop at the tip (with upstream main 77029ecb merged): 3,171 passed. The 8 that still fail need a graphics adapter the cloud box lacks (`family_labels` multi-line, `family_modify_3d` x2, `family_nav3d` x2, `family_sketch` finish/cancel colours from #856, `family_views::gpu`, `family_zoom::gpu`), and they pass on a machine with a card.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings` and `cargo i18n check` are clean.
- New test files: `crates/core/src/detail_item_tests.rs`, `detail_order_tests.rs`, `detail_line_based_tests.rs`, `crates/ui-egui/src/tests/detail_items.rs`. Hostile payloads for `detail_component`, `arrange` and `line_based` are in `detail_tests::sweep_payloads`.

Docs: `docs/areas/detail-items.md` (new), with pointers from `families.md`, `annotation-families.md`, `views-and-graphics.md` and `status.md`. Translations regenerated.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6vw4xeHRqSUvzzCpD
