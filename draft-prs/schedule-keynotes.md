<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1112, and through it on #1109, #1096 and #1059.** The diff here includes their commits until they merge. It also carries #1122's one commit, so the checks can run.

## In short

Today there is no list of keynotes: each note is typed by hand, and nothing lists them. With this, a project loads the office's own keynote file, a key and its text on each line. Types are given a key, a tag shows the key or its text, and a legend lists each keynote in use once.

Load a newer file and every note with that key is worded again. The legend can also list only the keynotes that are tagged.

This is dansity's work, brought together with ours as dansity suggested, so that everything on schedules is in one place. dansity's commits are here under their own name.

## What it takes in

- #1078: keynotes as a classification table, their tags, and the legend as a schedule.

## How it fits with ours

- The legend goes on as many sheets as you like, as every schedule does in #1059, and is offered in New Schedule beside the ready-made ones of #1096.
- A legend open on screen now follows the tags as soon as one is added or removed.

Placing notes in a view, keynotes on a material or a wall layer, and adding or editing a note inside BIMCraft come in a pull request of their own on top of this one (#1089).

## Tests

Run on the last pull request of the row, which holds this one and all the others: the engine's tests, the window's, the whole-program tests and clippy. What failed at first is fixed or corrected here and was run again. A few small fixes to undo, find and Tab in the grid came after that run; the window's schedule, key and undo tests pass with them, and the checks here run everything on the final commits. One window test fails on the software graphics card used, with or without this change (`the_card_draws_a_section_box_s_caps…`).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6rZtM8UQ2fzbJTFx6
