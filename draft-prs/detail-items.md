<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today BimCraft's only 2D families are annotations and title blocks. A Generic Annotation with Scale with View off already draws at the building's size, but nothing marks it as a piece of construction. It isn't in its own category, it has no draw order against the view's other detail, and it can't stretch between two points. Those are the things a drafter needs to block in a cornice or draw studs in a section.

This PR adds Revit's Detail Items as their own family category (`detail_item`). Detail items are placed with Annotate > Detail Component in plans, sections, elevations and callouts, at the model's size. The view's detail elements can be stacked with Bring to Front and Send to Back (`arrange`). A detail item family can also be line-based: it is placed by two clicks, stretched by an instance `Length`, and has a grip at each end.

The payoff is that a section can be detailed the way Revit users already work: a 2x6 block drawn once as a family, then placed, stretched and stacked over a masking region, instead of loose lines. This is the groundwork for repeating detail components, detail items nested in profiles (cornices, curtain wall mullions) and Detail Item schedules and tags, which come as later PRs.

Draft, based on upstream main at 2165e6fe (2026-12-18). It stacks on no other PR, but main has moved a lot since, so I'll merge main again before review.

## The category (`family.rs`, `commands.rs`, `graphics.rs`)

- `Category::DetailItem` (`detail_item`), a paper-kind family drawn at the model's size, never scaled with the view. Its graphics category is `detailitem` in Visibility/Graphics and Object Styles. It is never on a sheet and never in IFC.
- `detail_component {family, type?, view, at, angle?, end?, params?}` places one in a plan, a section, an elevation or a callout. It reuses the `Annotation` instance, so move, rotate, mirror, copy, paste and detail groups all work on it.
- A placed family keeps its category. Loading one over it with another category is refused while it has instances placed.

## Draw order (`draw_order.rs`, `arrange`)

- Detail lines, filled and masking regions, detail items, repeating details and detail groups each get an `order` in their view. `arrange {ids, to: front|back|forward|backward|n}` is Revit's Bring to Front, Send to Back, Bring Forward and Send Backward.
- A detail group sits in the stack as one element, and its members can't be arranged on their own. Copies and pastes go on top, as in Revit.
- The desktop puts Arrange on Modify when detail elements are selected.

## Line-based detail items (`family/options.rs`, `model.rs`)

- The family option `line_based`, only for a detail item, gives the family an instance `Length`. `Annotation.end` is its second point. `Length` is the distance between the two points, and the item turns with the line.
- Its two points are checked as a detail line's are (at least 1 mm apart, within the model's coordinates). Move, rotate, mirror, copy, paste and detail groups carry both ends.
- `line_based` can't be switched while the family has items placed. The refusal says what to do: delete them, or make a new family from the other template.
- Detail items can go in detail groups (`groups::kind_of`).

## The desktop

- Annotate > Detail > **Detail Component** places the detail item picked (the project's first by default).
- File > New > Family has **Detail Items** and **Detail Item line based**.
- A line-based item takes two clicks, its start and its end. Between the clicks it shows stretched to the cursor, with its length beside it. Once selected it has end grips. All of this works in plans, sections, elevations and callouts. The section and elevation case needed a new `Tool::Component` arm in `section/tools.rs`, since the tool hadn't reached sections before.
- The Inspector counts it as Detail Items, and Properties shows its `Length` greyed.

## Screenshots

Detail items in a plan (Revit-style layout, light; BIMCraft layout, dark):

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

- Core lib, at 65f49947 (slice B): 4,377 passed, 0 failed, the hostile-params sweep included. Core integration tests (`--test '*'`): 312 passed. The tip adds one core test (`line_based_doesnt_change_while_the_familys_items_stand`), and the `detail_line_based` tests pass at the tip (7 of 7).
- Desktop at the tip: 2,893 passed. The 7 that failed need a graphics adapter the cloud box lacks (`family_labels` multi-line, `family_modify_3d` x2, `family_nav3d` x2, `family_views::gpu`, `family_zoom::gpu`), and they pass on a machine with a card.
- `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` are clean, except for two lints that upstream already has (`railings/path.rs` `manual_range_contains`, `render.rs` `drop_non_drop`) under Rust 1.97.
- New test files: `crates/core/src/detail_item_tests.rs`, `detail_order_tests.rs`, `detail_line_based_tests.rs`, `crates/ui-egui/src/tests/detail_items.rs`. Hostile payloads for `detail_component`, `arrange` and `line_based` are in `detail_tests::sweep_payloads`.

Docs: `docs/areas/detail-items.md` (new), with pointers from `families.md`, `annotation-families.md`, `views-and-graphics.md` and `status.md`. Translations regenerated.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6vw4xeHRqSUvzzCpD
