<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Every drawing set has a sheet of general notes: numbered lines, lettered sub-items, a few columns, often kept in Word. Today a text note is one plain block, so the numbers are typed by hand, each column is a separate note, and a paste from Word loses its lists and bold. Changing a word on every sheet means opening every note, and nothing catches a misspelling before the set goes out.

This makes a text note hold all of it. Items number themselves, the text runs in columns and on into another note or the next sheet, and a paste from Word keeps its lists, indents and bold. Words can be found and replaced across the whole project, and its spelling checked.

The payoff is that adding a note in the middle takes one line of typing: every number after it moves on and the columns and sheets fill again on their own.

![One note in three columns, with numbers, letters and hanging indents](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/text-notes/general-notes-in-columns.png)

![The List menu while a note is written](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/text-notes/list-menu.png)

The full CI passed on every Linux and Windows job at cb82a688, before main at cd72e63d was merged in, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52201678230). It doesn't show green because its macOS jobs were cancelled, for want of a machine.

The paste hasn't been tried with Word itself yet, only with text in the form Word writes.

## What changes

- **Lists.** While a note is written, List on the Options Bar makes the paragraph a bullet, 1. 2. 3., A. B. C., a. b. c., I. II. III. or i. ii. iii. Enter starts the next item, Tab and Shift+Tab change the level (1., then a., then i.), and Enter on an empty item ends the list. Numbering can start at 1 or carry on from the list before.
- **Hanging indent.** Hanging, beside the list: the lines after a paragraph's first start further in, and its first tab lands there too, so a list of abbreviations lines up.
- **Width and columns.** A selected note has a grip on its side for its width and, in columns, one at its foot for their height. Left alone, the columns are balanced. Column Width, Columns, Column Gap and Column Height are in Properties too.
- **Spacing.** Line Spacing and Paragraph Spacing on a text type, and on a note that differs from its type. A type's spacing also applies to the tags and labels lettered in it.
- **Continue in Another Note.** Select a note, press the button and click where the rest goes, on the same sheet or the next. It stays one text: the caret goes from note to note, a numbered item that doesn't fit goes over whole, and the type and spacing are the same in all. Selecting one frames them all, with arrows for their order. Join with Previous Note, or deleting one, gives its text back to the others.
- **Paste.** Lists and their levels, starting numbers, indents, bold, italic, underline and tables come in from Word, Google Docs, LibreOffice and browsers. Numbers typed as text are read too, when they are a list. Ctrl+Shift+V pastes the text alone.
- **Find/Replace**, on Annotate beside Text. It looks in notes, text typed at dimensions, note blocks and tables, room names and sheet names, in the whole project, this view or the selection. What it finds is listed as you type; a click on a row opens the sheet or view and selects the text. Replace does one, Replace All the rest, as one undo step. Text in a group is left as it is, and the window says how many. The window stays beside the drawing.
- **Spelling**, beside it. It lists the words not in the dictionary, with suggestions, and Change, Change All, Ignore and Add to Dictionary, which keeps the word in the project. The dictionary is English, American in projects of feet or inches and either spelling in others, and knows about 420 words of building (soffit, muntin, wainscot). Words in capitals are checked too; short ones like GWB and TYP are left alone.
- **All Caps** on a text type: its notes, tags and labels are drawn in capitals, and the text stays as it was typed.
- **Commands.** `text`, `text_type` and `modify` take the same things; `text` also takes `continues` (a note's id) and `html`. New: `find_replace`, `check_spelling` and `spelling_words`.
- A note can hold 30,000 characters (it was 4,000), enough for a full sheet of notes.

Numbers are worked out and never stored in the text. A note that uses none of this is laid out as before.

4) and (4) are pasted as 4., since that is how a note writes them. A number like 1.2 stays as typed text.

File format 52: an older build can't show these notes and would lose part of them on save, so it says the file is newer instead.

One new direct dependency, `arboard` (MIT or Apache-2.0), which the window already uses through egui: egui hands over a paste as plain text only.

The dictionary is made from SCOWL's word lists, whose licence allows it with its notice, which is in `NOTICE`; the packed list adds about 300 KB to the program. It uses no spelling library, since the one looked at first (`spellbook`) is MPL-2.0.

## Not done

- Spelling in other languages, and marking words as they are typed.
- Keeping a heading with the lines under it at the foot of a column.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5acugsbHLP4dhBj2H
