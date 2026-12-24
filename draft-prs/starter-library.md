<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

> After review, the Starter Library is no longer a window of its own. It is now part of the Asset Manager. It also carries #1122's one commit, so the checks can run.

## In short

A new BIMCraft project starts with families, materials and types. A project made before a tool was added doesn't have that tool's types, and there's no simple way to bring them in.

The Asset Manager can now do that. It still lists what the open project has, and now that includes its families and types, with where each is used. A list at the top left switches it to BIMCraft's own library, or to any project or template of yours. Tick what you want and it comes in with whatever it needs, so an office can keep its windows, doors and trim in one file.

This could be a first step towards ready-made project templates. BIMCraft already opens `.bimt` templates but doesn't come with any of its own. Later there could be a few, each with starter families that suit that kind of project. This PR doesn't add any. It is the part that lists starter content and moves it between projects, which templates could use too.

![This project's wall types, and what uses the one picked](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/starter-library/light-project-walls.png?v=2)

![The title blocks a project lacks, ready to tick](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/starter-library/dark-bimcraft-title-blocks.png)

## What it does

- **One window.** The source is This Project, BIMCraft, or a file of yours. Categories are at the left, the entries in the middle, and the details of the one picked at the right. Search goes through every category. Line styles are shown at their own weight and colour.
- **This Project** is the Asset Manager as it was, with import, export and delete, plus the project's families and types. Those two are listed with their uses but can't be exported or deleted from here yet.
- **A library** says what the project already has. The details say what else comes in with an entry. They also say when it would use a material of the project's own that differs from the library's.
- **What the project has is never written over.** It is skipped, or with `existing: rename` the library's comes in beside it as `name 2`.
- **Where it is.** It moves out of Annotation Settings to its own button on Insert, because Manage has no room left on a narrow window and most of what it does now is bring things in. The Materials window on Manage has a button that opens it. Load Family and Select Title Block open it on the library and take what was added.
- **`starters`**, a new command, lists a library or brings in what is named, as one undo step. `path` reads another project or template as the library. `assets` now lists `families` and `types` too.
- **A plain title block** in the library, for sheets from 11 x 17 in to 36 x 48 in.
- **One place for a tool's starters**: a tool adds them to `Model::new_in`, and they are in the library with no list to keep up.
- **Nothing is worked out per frame**: files are read and pictures drawn once, on a thread.

`assets` also reports some uses it missed before: the materials of fascia, railing and framing types.

![The plain title block on a 24 x 36 in and an 11 x 17 in sheet](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/starter-library/title-block.png)

No file format change. How it works is in `docs/areas/assets.md` and `docs/areas/starter-library.md`.

## Not in this PR

- Ready-made project templates, as above.
- Families and types in a `.bima` file, or deleted from this window.
- Replacing a type the project has changed with the library's.

## Checks

- [x] `cargo fmt --check`, clippy (Rust 1.101, also without LAZ) and `cargo i18n check`
- [x] The engine: 4,912 tests and the 322 in `crates/core/tests`
- [x] The desktop: 3,122 tests, and the Asset Manager's and line styles' again after their last small changes. One more, the graphics card's section box caps, fails here on a software renderer.
- [x] The other crates: 737 tests
- [x] The hostile-params sweep: every command before the merge into the Asset Manager, and since then the shards with the two commands it changed (`assets`, `starters`)

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9mswfzzGHhiBbjubb
