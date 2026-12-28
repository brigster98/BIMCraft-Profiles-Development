<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Five bugs, each reported on its own and each fixed in a commit of its own:

- **Groups:** a phase, a design option or a project parameter that something in a group uses can be renamed, merged or removed. It was refused, and the only way out was to ungroup.
- **Duplicate with Detailing** works on a plan that holds a detail group, and gives the new view its own copy of the group. It was refused.
- **Insert from File** takes a project whose reference plane has a name this one uses. The plane comes in as `Center 2`, as levels and grids already do. The whole insert was refused.
- **DXF and DWG:** exporting a 3D view says it can't be done and what to export instead. It used to report success and write an empty drawing.
- **Curbs:** a curb no longer shows on the plan of the highest level, however far up that is.

The payoff: these commands now do what they say, without workarounds.

Fixes #1166, fixes #1167, fixes #1168, fixes #1169, fixes #1170.

## What it changes

- **Groups** (#1166). A group type keeps its own copy of its members. The commands changed the placed members and not that copy, so the check found the two different and undid everything. `phasing.rs`, `parameters.rs` and `commands.rs` now change both. Accepting or deleting a design option takes the members of the options that go out of their groups; a group left with nothing goes, and so does its type.
- **Duplicate with Detailing** (#1167). A copied detail group still listed the members of the group it came from. In `duplicate_view`, what the copies say of each other now goes to the copies. This takes in what main already did for a revision cloud and its tag. In `groups.rs`, a detail group made in a level's own plan and placed in another plan of that level has its members in that plan.
- **Insert** (#1168). `insert.rs`: reference planes' names join the ones that are kept apart.
- **DXF** (#1169). `export/formats/line.rs`: a 3D view is reported as not written, with the reason. Plans asked for in the same export are still written. Line drawings of 3D views would be a feature of their own.
- **Curbs** (#1170). `render.rs`: one function, `curb_shows`, decides which plans show a curb: its own level's at any height, another's where that plan's view range reaches it. Bent curbs with a line of their own included.

Nothing changes in the file format.

## Tests

Each bug was repeated on main at e81377e0 first.

- `groups::tests`: seven new tests, six on renaming, merging and removing what members use, one on a detail group placed in another plan of its level.
- `plan_view_tests::detailing_copies_a_detail_group_and_a_dimension_with_what_they_hold`
- `insert::tests::reference_planes_come_in_under_names_of_their_own`
- `export_tests::a_3d_view_isnt_written_as_an_empty_dxf`
- `hardscape_tests::a_curb_shows_on_its_own_levels_plan_and_where_another_plans_range_reaches_it`

All of these fail on main and pass here. One more, on symbols and tables in Duplicate with Detailing, passes on both and keeps it so.

With main at cd72e63d merged in, 854 core tests around the changes pass locally on Linux, with `cargo fmt --check`, the core's clippy and the catalog check.

The full CI passed on every Linux and Windows job at 67c37e5c, before that merge, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52145948969). It shows red because its macOS jobs never started, for want of a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF68dWHg6HDRHjkH64J
