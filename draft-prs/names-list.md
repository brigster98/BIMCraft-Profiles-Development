<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A material can be named by many things: a wall's layer, a stair, a railing's rail, a curb, a component. Today rename, delete, Purge Unused, the Asset Manager and Insert from File each keep their own list of those things, and each list misses some. So renaming a material that a stair uses is refused, and the Asset Manager says that nothing uses it.

This PR makes one list, `names.rs`, and all of them read it. Rename follows a material everywhere, delete says what still uses it, and purge leaves it alone.

A new tool no longer needs its own fix in five places. When someone adds a field to a type, the code doesn't compile until they say whether that field is a name.

## What was wrong on main

- Renaming a material was refused when a stair, beam, railing, framing, mullion or curtain panel type named it. In the sample house, 7 of the 30 materials can't be renamed.
- The Asset Manager showed 0 uses for a material of a stair, ramp, railing or framing type.
- Purge Unused failed when a stair type or a ramp type's layer named the material, and a ramp type could lose its own material.
- Insert from File was refused for a file with a ramp, framing system or toposolid type of its own, and a component's own material didn't follow its name in this project.

## What changes

- `Model::names_mut` gives every name the model holds of a library entry, with who holds it. `Model::entry_names_mut` gives what one entry names. Material rename and delete, `delete_type`, `purge`, `assets`, `delete_assets`, `insert` and project files read them.
- Each type says what it names in a `names_mut` beside its fields, which takes the type apart in full.
- A refused delete names the users.

## Files

`FORMAT` doesn't change. Names that are new to the list are still written as names, not GUIDs, so main opens files saved by this branch. Twenty projects saved by main and saved again by both builds came out byte for byte the same.

## Tests

- `tests/library_names.rs` holds 19 kinds of thing that name a material, and every category of type, to rename, delete, purge, Used by, Insert from File and a round trip through a file. It names any new category that has no row.
- `cargo fmt --check`, `cargo clippy` and `cargo i18n check` are clean. The full suites pass, but for one graphics card test (`the_card_draws_a_section_box_s_caps…`), which fails without a real card, on main too.
- Five older tests expected a refusal to say "used 1 time" or "paint of floor"; it now names what uses the entry, so their wording changed.
- Opening the 20-storey sample and listing its assets takes the same time as on main.

## Left for later

- A legend's list of types, and the line styles and fills of stair and ramp types, aren't followed yet.
- Toposolid types have no id or GUID in the library, on main too. Adding them would change every file, so it isn't part of this PR.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5HajYUumLkVh9hUtL
