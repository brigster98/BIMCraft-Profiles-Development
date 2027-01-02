<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today the `family` command, which scripts and AI agents use, can delete a family that the project still needs. It only looks for placed elements. So it deletes the title block that a sheet type uses, or a chair that a saved group holds when no copy of the group is placed. That group can't be placed afterward.

With this PR, the command refuses, and says what uses the family.

Deleting a family in the Project Browser was already safe, because it uses `delete_type`.

## What it does

`family` with `delete` now also asks the one list of names (`names.rs`) that `delete_type` reads, after its own check for placed elements. That covers sheet types' title blocks, members of groups, tag types, headings and technical standards. For example: ``family `Chair` is used by …: change or delete what uses it first``.

The message for placed elements stays as it was. A `dry_run` of a delete gives the same refusal. The file format doesn't change.

This goes with #1488, which does the same for styles and types. Neither needs the other.

## Tests

One new test in `delete_type_tests.rs`: a sheet type's title block, and a member of a group with no copy placed. Main deletes both.

[The full CI run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53311596972) on our fork, with main 404de135 merged in, passed all 12 Linux and Windows jobs. macOS passed too, except its core job, which was cut off with no result.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9VPk6cGvKggJZdwK9
