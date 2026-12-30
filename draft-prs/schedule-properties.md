<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Draft until #1306 is in. [The full tests](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52659436914) passed in our fork on Linux and Windows, all but one point cloud test that runs out of time now and then and that #1296 has since changed on main._

**Depends on #1306.** The diff here includes its commits until it merges, and it conflicts with main until #1306 has the new main; we'll follow it then.

## In short

Schedule Properties has five tabs today. To set up one column you pick it on Fields, then find it again on Formatting, and its heading, alignment and totals are in three places. Fields is two lists with Add, Remove, Move Up and Move Down between them, and Appearance has tabs inside a tab, so most of its settings are out of sight.

This lays the same settings out again, and changes none of them. There are four tabs: Fields, Filter, Sorting/Grouping and Appearance. On Fields the schedule's columns are one list: drag a column by its grip to move it, press its cross to take it out, and press Add Field… to tick fields in a list you can search. The picked column's settings stand beside the list in four groups, Heading, Cells, Column and Values, with its conditional formats under them. Appearance is one page, with every text zone in one small table and every line in another.

Every change is still one `schedule` or `schedule_style` command, applied as it is made.

![Fields: the schedule's columns in one list, the picked column's settings beside it](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-window/2-fields-door.png)

![Adding fields: ticked in a list that can be searched](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-window/2b-fields-door-adding.png)

![Filter: the filters, then what the schedule lists](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-window/3-filter.png)

![Sorting/Grouping: a sort in two lines](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-window/4-sorting.png)

![Appearance on one page, every text zone in one table](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/schedule-window/5-appearance.png)

## What changed

- **Tabs.** `SCHEDULE_TABS` holds each tab with the number it is opened by. Number 3, once Formatting, opens Fields, so the ribbon's Schedule Formatting, Format Units and Conditional Formatting buttons and the Properties palette still open the right place.
- **Fields.** A new module, `schedwindow.rs`: the list of columns (a grip strip to drag by, a cross on the picked row, Move Up, Move Down and Remove on a right click for who does not drag), and Add Field…, which shows the fields there are with a tick on each column, a search box and the "Fields from" list of #1306. A tick taken off and put back before Done brings the column back as it was, where it stood. Calculated Value… opens its form beside the list.
- **A column's settings.** Alignment is two rows of three buttons with drawn symbols (left, centre, right; top, middle, bottom), so no language has a letter to translate; with none pressed, the schedule's own setting is outlined. Orientation, Text Type and Case name the schedule's value when the column sets none, as "Horizontal (schedule)". "Calculate totals" is the Calculation list of #1306 alone; the separate tick box is gone.
- **Filter.** The filters, then what the schedule lists: phase and links, the chosen elements, and the plans it is held to, each under its own word.
- **Sorting/Grouping.** A sort is two lines: field, direction, Header, Footer and Show count; then Blank line, Footer title and "List these first".
- **Appearance.** No tabs inside. Styles is one row: the style, Apply style, Follow it (with "Follows A" beside it when another style is picked in the list), and Manage… (New schedules take it, Rename, Delete, From a Project…). Title, Heading, Cells and Totals are the rows of one table; Frame, Title, Header, Rows, Columns and Totals the rows of another.
- **Sizes on paper.** Column width, the four row heights and cell padding are written as the project writes a size on paper (`Units::paper`, `Units::parse_paper`): inches in a project of feet and inches. Line weights and border widths stay in mm, as pens are elsewhere.
- **Wording.** "Not held to chosen elements" is "Every element of the category"; the plans' "Everything" is "All plans"; "First:" is "List these first:". Filter and Sorting/Grouping take a row away with a cross, which a screen reader still hears as Remove.
- `crates/ui-egui/CLAUDE.md` names the new module.

## Not in this PR

- No engine change, no new command or parameter, no file format change.
- The schedule's ribbon and its right-click menu are as they were.
- The grip strip is drawn as the one in the wall layers editor of #1269; the two can share one function when both are in.

## Tests

- `tests/schedule_window.rs`: the four tabs and Formatting's number opening Fields; a field ticked in and out, with the search; a column taken out by its cross; a column dragged by its grip to another place, and let go where it stood; a tick put back bringing its column back with its heading.
- Tests that drove the old controls now drive the new ones (`tests.rs`, `tests/schedfields.rs`, `tests/schedstyle.rs`).
- `cargo fmt --check`, clippy with `-D warnings` on the desktop crate and `cargo i18n check`: clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9dTSBDsWGcMjrAWU9
