<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Draft: it works, and [the full tests](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52668727868) are still running in our fork._

## In short

Four everyday commands were refused where they should simply have worked. Each is fixed in a commit of its own.

- **Copy.** A named reference plane, a camera, a callout or a numbered section could not be copied, and neither could any selection that held one. The copy now takes the next name or number: `RP 2`, `Camera 2`, `D-02`.
- **Insert from File** was refused when both projects had a duplicated plan, an area plan, a callout or a numbered section called the same. It now comes in as `Furniture 2`, as levels and grids already did.
- **Revisions** could not be moved to another revision system once that system had an issued one. They now go to the end of its list.
- **Ready-made parameters** (Type Mark, Fire Rating and the others every project has) could not be renamed or changed until something had a value of them. Now they can.

## How to see them on main

- **Copy:** make a reference plane and name it, then copy it. "reference planes ... are both named `RP`; a name is one plane's".
- **Insert:** duplicate a plan and call the copy Furniture, in two projects. Insert one into the other. "another view is already named `Furniture`".
- **Revisions:** make a second revision system with one issued revision in it. Move a revision that isn't issued from the first system to it. Refused, since it would come before the issued one and change its number.
- **Parameters:** in a new project, rename Type Mark. "it needs a category", which it has.

## What it changes

- **Copy and insert.** `names::next_like` gives the next free name: a number at the end counts on (`D-01`, `D-02`), and a name without one gets a 2. `duplicate` in `commands.rs` uses it for copies, so Copy, Array and Mirror all do. In `insert.rs`, the list of names kept apart now has the plans that aren't a level's own, callouts, and the numbers of sections, elevations and callouts. A callout named after its number keeps the two in step.
- **Revisions.** In `commands/revisions.rs`, a revision given another system goes last in the list. One that is issued still can't change system.
- **Parameters.** `parameter` with the name of a ready-made one makes it first, just as its first value does, and then changes it. With `categories` given it still makes a parameter of the project's own, as before. Deleting one that nothing has a value of says that there is nothing to delete.

Nothing changes in the file format.

## Tests

- `tests::a_copy_of_what_has_a_name_or_a_number_of_its_own_takes_the_next`
- `insert::tests::plans_and_numbered_sections_and_callouts_of_a_name_both_have_come_in_beside_the_others`
- `revision_tests::a_revision_moved_to_a_system_with_an_issued_one_goes_after_it`
- `type_mark_tests::one_every_project_has_is_changed_before_anything_has_a_value_of_it`

Each bug was repeated by commands on main first.

With the related tests around them, 190 pass locally on Linux.

The full CI on every Linux and Windows job is running in our fork: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52668727868).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8LgbXARRBuVEZXjGp
