<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

An architect has to state a building's square footage: so much on the main level, so much upstairs, with the garage, porch and patio counted apart. It is measured to the outside of the walls' studs. BIMCraft's rooms stop at the inside of the walls, so today that number has to be worked out by hand.

This adds area plans. Lines are taken from the exterior walls in one command, or drawn. An area placed inside a closed loop of them reports its size, and a table adds the areas up by group.

The numbers on the plans, in the table and in its totals come from one place, so they always agree. This is the engine, through commands. The desktop tools come in a later PR.

![Two area plans on a sheet with the Area Summary beside them](https://raw.githubusercontent.com/brigster98/bimcraft-profiles-development/pr-assets/area-plans/pr-area-plans-and-summary.png)

*A made-up house: two area plans and the Area Summary on a sheet. The white rectangles are stair openings, left out of the count.*

## What it adds

- **`area_line`** draws the boundaries, or takes them from walls: `{walls: "exterior"}` follows the outside of the building at the studs, and `walls: [ids]` takes the walls named. Corners are closed. Running it again after walls move brings the lines back to them.
- **`area`** is placed at a point and covers the loop round it, less any loops inside. Neighbours share one line. A loop with no area in it is a void, such as a stair. With no closed loop, an area has no number instead of zero, and the plan, its row and any total it would count in say NOT ENCLOSED.
- **`area_type`** gives an area its colour and the group it is added in. Livable, Garage, Patio and Porch are only a start: types and names are the user's own.
- **`area_set`** keeps separate ways of measuring the same building. A project starts with Gross Building and Rentable.
- **`area_plan`** makes the plan view, with the building in halftone behind.
- **`schedule {template: "area_summary"}`** makes the table. It uses two new options that any schedule can have: `footer` (a total after each group) and `grand_total: false`.

The write-up is `docs/areas/area-plans.md`. The code is `areas.rs` and `commands/areas.rs`.

## Worth a look

- **Rounding is a choice, not settled.** Each area is rounded first (a whole square foot, or 0.01 m²), then the rounded numbers are added, so every printed column adds up. Adding first and rounding last can differ by a foot or so. It is one function, easy to change.
- **`FORMAT` goes to 23**, the next free number. If another PR takes it first, this one moves up.

## Tests

- `crates/core/tests/area_plans.rs` is new: 28 tests.
- Full run on this commit: core library 4,890 passed, none failed, and all the core's integration tests pass. The rest of the workspace: 3,846 passed, 1 failed.
- The one failure is `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`. It fails with the same assertion on `main` (77029ecb) on the same machine, which has only a software graphics driver.
- Clippy (Rust 1.100, warnings as errors), `cargo fmt --check` and `cargo i18n check` are clean.

## Not in this PR

- Desktop tools for drawing lines and placing areas.
- Lines that follow their walls by themselves. Until then a line that is off its wall is warned of.
- A styled area tag.
- Colour legends, and areas in IFC.
- The summary sorts by type and name, not level by level, and a schedule saved as CSV or a workbook writes m², as every schedule does.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7YYTN3Q2q5boa6e18
