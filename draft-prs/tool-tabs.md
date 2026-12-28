<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Draft: it works; the full test run is still going._

## In short

Starting almost any tool switches the ribbon to a green "Modify | Place …" tab. For most tools that tab shows nothing but the Modify tab's ordinary panels, so the ribbon you were working on is swapped away for nothing: after placing a text note you click back to Annotate for the next one.

With this, a tool gets a green tab only when it has something to show there. Text, Tag, Section, Room, Level and about forty others now leave the ribbon on the tab they were started from, and the Options Bar still names the tool. A sketch, a stair, a wall and the other tools with panels of their own keep their tab as before.

A few placing tools get choices they lacked, after the Modify panels, which stay where they are: Reference Plane, Grid and Room Separator get Line and Pick Lines with an Offset; Door, Window and Column get Load Family and Tag on Placement; the dimension tools show the dimension kinds, so another kind is one click.

![Door: Load Family and Tag on Placement after the Modify panels](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tool-tabs/door-ribbon-black.png)

![Grid: Line and Pick Lines](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tool-tabs/grid-ribbon-black.png)

![Text: the Annotate tab stays, the Options Bar names the tool](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tool-tabs/text-no-tab-ribbon-black.png)

![The Tools palette: the tool's choices come first](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tool-tabs/door-tools-dark.png)

## What changed

- `BimApp::tool_tab` lists the tools with nothing of their own for a tab; `context_tab` is what the tab row, the fall-back and `set_tool` ask. `context()` still names the tool for the Options Bar and the Tools palette's heading. With no tab, the Options Bar's name is the one a screen reader hears.
- `tool_panels`, drawn after the Modify tab's panels on the ribbon and first down the Tools palette (where the end is out of sight). The panels use `ribbon::kept`, so in a narrow window the Modify tab's own panels fold before the tool's.
- `draw.rs` `datum_panel`: Line and Pick Lines for Reference Plane, Grid and Room Separator. Pick Lines lays the new line along a straight line, wall or grid, beside it by the Offset on the side clicked, through the same `reference_plane`, `grid` and `room_separator` commands.
- `tool_tab.rs` `placing_panels`: Load Family (the Component tool's own action) and Tag on Placement, which ticks this kind in the plan's Tag as You Draw through `graphics`. It is greyed, with the reason, outside a plan, where a view template sets the tags, and where the kind has no tag type yet.
- The dimension tools show the Annotate tab's `dimension_panel`.
- `docs/areas/desktop.md` has the rule; `crates/ui-egui/CLAUDE.md` names the new module.

## Not in this PR

- Level has no tab: its elevation is typed on the Options Bar, and Pick Lines for a level belongs in an elevation.
- No tool's own behaviour changes otherwise; no engine change.

## Tests

- `tests/tool_tabs.rs`, 14 tests: a tool with nothing of its own leaves the tab and is named on the Options Bar; a wall, a sketch and a selection keep their tabs; each new panel, in a wide and a narrow window and down the Tools palette; Pick Lines for a plane, a grid and a separation line; Tag on Placement on and off.
- `cargo fmt --check`, clippy on Rust 1.100 and `cargo i18n check`: clean.
- The whole desktop suite is still running on this tip; on the same change over the previous main it was 3,973 passed, 46 ignored, 1 failed: `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, on a software graphics driver with no card, where it fails on `main` too.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8ieSYfB2DjMgKAkBd
