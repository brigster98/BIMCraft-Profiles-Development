<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A sheet has one title block. Copying one from another sheet and pasting it onto a sheet that already had one was accepted, and the project saved. The next time that file was opened, it was refused, so the project was locked out.

After this PR the paste is refused right away, with the message BIMCraft already had for it, and nothing changes in the project. Pasting onto a sheet with no title block still works.

The payoff: a paste can no longer save a project that can't be opened again.

Fixes #1164.

## The cause

Opening a file checks the whole model, and one of its rules is one title block a sheet. After a command only what the command touched is checked (`Model::check_changed`). The pasted title block was checked by itself, without the one already on the sheet, so the rule had nothing to compare it with.

## What it changes

- `Model::check_changed`: when a title block is among what is checked, the other title blocks of its sheet are too. They are found through the lookup, so an edit still doesn't look through the whole model.
- `Model::is_title_block`: the question both places ask, in one function.

## Tests

- `title_block_sheet_tests::a_title_block_pasted_onto_a_sheet_that_has_one_is_refused`, written first and seen failing: the paste is refused by sheet number, the model is left as it was, and onto a sheet with no title block it goes in.

525 core tests on sheets, title blocks, walls, profiles, mirroring and flipping pass with it. `cargo fmt --check` passes. **Still running:** the full test suites of the core and the desktop, on this branch.

It also carries #1122's one commit, so the checks can run.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF68dWHg6HDRHjkH64J
