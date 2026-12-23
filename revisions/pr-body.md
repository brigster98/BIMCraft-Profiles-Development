**Depends on #1045.** The diff here includes the commits under it until they merge.

## In short

Today a revision cloud holds a loose piece of text, and the title block prints whichever text is newest. There is no list of what was issued, no triangle beside the cloud and no table of a sheet's revisions, so an office types those by hand on every sheet.

Now a project has one list of revisions, each with its number, date, description, whom it went to and whether it was issued. A cloud belongs to a row of that list. Drawing one puts a triangle with the number beside it, and the sheet it is on lists that revision in its title block by itself.

Change a date or move a row once and every cloud, triangle and sheet follows. Once a revision is marked issued, nothing can change what was sent out by accident.

![A sheet with its clouds, triangle tags, and the revisions in its title block](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/revisions/sheet.png)

![The Revisions window](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/revisions/window.png)

![The tag's family in the Family Editor](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/revisions/tag-family.png)

## What it does

- **The list** (View > Sheet Composition > Revisions; `revision`, `revision_move`, `revision_merge`, `revision_delete`, `revisions`): add, reorder and merge rows. Numbers follow a numbering: numbers, letters or a list of your own, with a prefix, a suffix and a start. A number can be typed for one row; two rows can't be typed the same one. A revision can be put on a sheet that has no cloud of it, and taken off again.
- **Clouds** belong to a revision and are a category of their own, so views show and hide them apart from detail lines. Their arcs keep one length on paper at any scale.
- **The tag** is an annotation family, a triangle to start with. Edit Family opens it: add lines, change the label's font and size, add the date. Any other kind's tag type can be drawn by a family now too, and renaming a family keeps the tags that use it.
- **Each sheet's revisions**: a table drawn by the title block, which grows from a corner that stays put, and a revision schedule that goes on as many sheets as want it.
- **Numbered by project or by sheet.** By sheet, the first revision on every sheet is number 1.
- **Issued** keeps the row, its number and its clouds as they were until it is cleared. Numbered by sheet, that also holds what is on the sheet where a change would shift the issued number.
- **Insert from File** brings a cloud's revision with it as a new row, last in the list and not issued.

## Files from before

File format 26. A cloud's text in an older file becomes a revision of that number, and views that hid lines hide clouds too.

## Not in this PR

Dates print as typed. New projects' title blocks don't have the table yet: it is added in the Family Editor. A single word wider than its column in the title block's table runs over the rule.

## Tests

New tests cover the list, numbering by project and by sheet, clouds, what Issued holds, files from before, the tag, the schedule, the title block's table and the window. The full core, desktop and other crates' suites pass, but for one desktop test that needs a real graphics card (`the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`), which fails on the test machine without these changes too. Clippy and the format check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5Jjh1S2tjRxvAPAaT
