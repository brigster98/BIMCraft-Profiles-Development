<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A column today is a plain rectangle or circle from one level to the next. A column with a base, a cap or a tapered shaft, such as a porch column, can only be made as a generic family. That one doesn't follow its levels, isn't in the column schedule and is drawn in plan from above, so its cap hides its shaft.

This PR adds a Columns category to families. The Column tool places such a family like any other column: it stands from its level up to the next, and stretches when a level moves. Each column has its own levels and offsets. Only the shaft stretches; the base and cap keep their size if the family is drawn that way.

It is counted, hidden, styled, cut in plan and exported with the project's other columns.

In the Family Editor a column family has the same two levels: a base level and a top level, seen in the elevations. What is locked to the top level goes up and down with it.

It also carries #1122's one commit, so the checks can run.

![A column family selected in plan, its shaft cut and its base seen below](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/column-families/plan-selected-light.png)

![The same column in 3D, from one level to the next](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/column-families/3d-light.png)

![A column family in the Family Editor, its shaft locked to the base and top levels](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/column-families/family-elevation-light.png)

## How it works

- New Family > Columns starts one: a width, a depth and a `Height` each column has of its own, its shaft locked to a base level and a top level. `Height` is the dimension between the two; dragging the top level in an elevation changes it. The check refuses a column family without that `Height`, because it is what the levels set.
- A column family drawn without a top level is given one when it is loaded or opened, held at its `Height`. The rest of it isn't changed.
- The Column tool's Type Selector lists the project's own column types, then the families' as `Family: Type`. The Component tool leaves column families out.
- Properties shows Base Level, Base Offset, Top Level, Top Offset and Unconnected Height, as for any column. Typing a height is for one held to no level.
- The Type Selector also puts an existing column on a family, or back on a plain type. It stays the same element, with its id and GUID.
- Plans cut it at the cut plane: its shaft filled, its outline joined with a wall it stands in. A base wider than the shaft is seen below; a cap over the cut plane isn't.
- Schedules of columns, of either kind, gain Base Offset, Top Level and Top Offset.
- Schedules of columns gain a Family field and the families' own parameters; Width, Depth, Height and Volume work for both kinds.
- IFC writes `IfcColumn` and `IfcColumnType`.
- Tag by category and clash checks count it as a column.
- For agents: `column` takes `family` and `params`, and `modify` takes `family` on a column.
- The file format stays 22, which no release has yet, with a note by `FORMAT`.

## Speed

A placed one is a component, so its shape is kept as every component's is, and columns of one height share one. Its height is worked out only after a command that moved a level or changed it. What a plan cuts of it is worked out once for each shape and cut height and kept with the shape, so 400 columns with 96-sided shafts draw faster than the same family filed as a generic model. Turning the 3D view rebuilds nothing.

## Not in this PR

- Attaching one to a roof or a floor, and letting it bound rooms.
- Arrows at its top and base in the 3D view.
- Structural columns as families.
- Project parameters: it takes those of components, not of columns.

## Tests

- The engine suite (about 4,900 tests) and the window suite (about 3,100) pass, but for one graphics card test (`the_card_draws_a_section_box_s_caps...`) that also fails on main on the machine they ran on. The sweep of every command with hostile values passed in this PR's checks.
- New: 21 engine tests (`tests/column_families.rs`), one that holds a plan drawn again after an edit to the whole plan (`render/again.rs`), and 6 in the window.
- IfcOpenShell reads the exported columns and finds nothing to report.
- Clippy, formatting and translation catalogs are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8X2hFtLfChRxXxiUP
