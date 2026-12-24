<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1073.** The diff here includes its commits until it merges.

## In short

With #1073, a plan needs the shape of every roof it shows, to know which roof's hatch is on top. It works all of them out again each time the plan is redrawn, even when the edit was a text note.

With this change each roof's shape is worked out once and kept. It is worked out again only when the roof itself changes, or its level, its type or the roof it runs into.

On a house with 22 roofs, redrawing the plan after adding a note takes about 42 ms instead of 53.

## What changed

- `derived/roofs.rs`: each roof's heights, pieces and slopes, kept with the model and shared by its copies, so an edit or an undo finds them there. In tests every kept height is compared with one worked out again.
- Plans, and picking a roof's hatch, read what is kept.
- The drawings are the same as before.
- The first commit, the cache itself, is also in #1108, on top of #1061, which keeps the same shapes for another part of the plan. Both start from the same cache, and this one adds a part to `derived/roofs.rs`, so whichever merges second keeps the longer version of that file.

## Times

The same build with the cache off and on, 100 notes added one after another, four runs each way:

| Redraw after a note | Before | After |
|---|---|---|
| Fastest | 52 to 53 ms | 40 to 44 ms |
| Fastest quarter, at most | 56 to 60 ms | 45 to 48 ms |

## Tests

New tests: what is kept is right after an edit of the roof, its level, its type and the roof it joins, and after each undo; and a plan redrawn after a note works no roof out again.

Passing on this branch:

- Engine: 4,950 tests, the long sweep that feeds every command bad values among them.
- Window: 3,126 tests. One fails, `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`: it needs a graphics card, which the test machine lacks, and it fails on main there too.
- Integration, command line and translation tools: all 48 groups.
- Clippy 1.100 on the whole workspace, and the translation check.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9me4LLseAj4NhdbJh
