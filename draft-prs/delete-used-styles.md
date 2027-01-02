<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today you can delete a filled region type that a family's symbol is filled with. Nothing warns you, and the symbols you placed disappear from the drawing. A line style goes the same way. The Asset Manager already refuses both and says who uses them, but the fill and line dialogs don't.

With this PR, they all refuse, and name the family.

## What was wrong

Each type's command (`filled_region_type`, `line_style`, `text_type` and so on) looked for users with a check of its own, and some of those checks didn't know about families' symbols. `delete_type` and the Asset Manager read the one list of names in `names.rs`, which does.

## What it does

Fourteen commands now end their `delete` with that list, through one small function, `unused`: line patterns, line styles, fill patterns, filled region types, text types, dimension types, grid, section, elevation, level and viewport types, both spot types, and phase filters.

- The messages they had stay as they were. The new one comes only for a user they missed: ``filled region type `My Fill` is used by family Mark: change or delete what uses it first``.
- A dimension type used by a 3D dimension was already kept, but the message was about the dimension, not the delete. It now says who uses the type.
- A technical standard's own copy of a type still goes with the type, as before.

The file format doesn't change.

## Tests

Three new tests in `delete_type_tests.rs`: a family's symbol, a 3D dimension and a view's graphics, and a standard's own copy. The first two fail without the fix.

[The full CI run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53312700572) on our fork, with main 404de135 merged in, passed all 12 Linux and Windows jobs. The two macOS jobs got cut off with no result.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9VPk6cGvKggJZdwK9
