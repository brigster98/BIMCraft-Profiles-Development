<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Every drawing set has a sheet of general notes: numbered lines, lettered sub-items, a few columns. Today a text note is one plain block, so the numbers are typed by hand, long lines are broken by hand, and each column is a separate note.

This lets one note hold all of it. Items number themselves, long lines wrap under their own text, and the note runs in as many columns as you ask for.

The payoff is that adding a note in the middle takes one line of typing: the numbers after it move on and the columns fill again on their own.

![One note in three columns, with numbers, letters and hanging indents](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/text-notes/general-notes-in-columns.png)

![The List menu while a note is written](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/text-notes/list-menu.png)

**This is a draft.** The tool works and its own tests pass; the full test suites are still running, and two small things in the window are being tidied: the height grip when the last column runs over, and keeping a selected note's layout between frames.

## What changes

- **Lists.** While a note is written, List on the Options Bar makes the paragraph a bullet, 1. 2. 3., A. B. C., a. b. c., I. II. III. or i. ii. iii. Enter starts the next item, Tab and Shift+Tab change the level, and Enter on an empty item ends the list. Numbering can start at 1 or carry on from the list before.
- **Hanging indent.** Hanging, beside the list: the lines after a paragraph's first start further in, and its first tab lands there too, so a list of abbreviations lines up.
- **Width and columns.** A selected note has a grip on its side for its width and, in columns, one at its foot for their height. Left alone, the columns are balanced. Column Width, Columns, Column Gap and Column Height are in Properties too.
- **Spacing.** Line Spacing and Paragraph Spacing on a text type, and on a note that differs from its type. A type's spacing also applies to the tags and labels lettered in it.
- **Commands.** `text`, `text_type` and `modify` take the same things (`width`, `columns`, `column_gap`, `column_height`, `line_spacing`, `paragraph_spacing`, `paragraphs`).
- A note can hold 30,000 characters (it was 4,000), enough for a full sheet of notes.

Numbers are worked out and never stored in the text. A note that uses none of this is laid out as before.

File format 48: an older build would show such a note unbroken and unnumbered and lose the rest on save, so it says the file is newer instead.

## Not done

- A note that carries on in another note or on the next sheet, with its numbering. That is next, as its own small pull request.
- Keeping a heading with the lines under it at the foot of a column.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5acugsbHLP4dhBj2H
