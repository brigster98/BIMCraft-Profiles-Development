<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

> **Being changed after review.** The Starter Library is moving into the existing Asset Manager, so there will be one window for all of it:
>
> - The Asset Manager gets a list of sources: this project, BIMCraft's own library, or a project file of yours. It will also list the project's families and types, and where each is used.
> - The separate Starter Library button goes away. The Asset Manager moves out of Annotation Settings and takes its place on Insert.
> - The library gets one plain title block, in building sheet sizes.
>
> The code here is still the first version, with a window of its own. The text and pictures below describe that version until the new one is pushed.

## In short

A new BIMCraft project starts with families, materials and types. A project made before a tool was added doesn't have that tool's types, and there's no simple way to bring them in.

This adds one Starter Library, on the Insert tab. It lists what a new project starts with, by category and with a small picture of each, and brings what you tick into the open project along with whatever it needs. Any project or template of your own can be opened as a library in the same window, so an office can keep its windows, doors and trim in one file.

This could be a first step towards ready-made project templates. BIMCraft already opens `.bimt` templates but doesn't come with any of its own. Later there could be a few, each with starter families that suit that kind of project. This PR doesn't add any. It is the part that lists starter content and moves it between projects, which templates could use too.

![The title blocks a project lacks, ready to tick](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/starter-library/title-blocks.png)

![Searching every category at once](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/starter-library/search.png)

## What it does

- **`starters`**, a new command. With nothing named it lists the library and changes nothing. With a `category` or `names` it brings those in, with their materials, profiles and patterns, as one undo step. `path` reads another project or template as the library.
- **What the project has is never written over.** It is skipped, or with `existing: rename` the library's comes in beside it as `name 2`. When something that comes in uses the project's own board or material and that differs from the library's, the reply and the window say so.
- **The window**: categories with counts, search across all of them with the hits counted by category, "In project" on what's already there, and a double click to add one. It also opens from Load Family and Select Title Block, and hands what was added back to them.
- **One place for a tool's starters**: a tool adds them to `Model::new_in`, and they are in the library with no list to keep up.
- **Nothing is worked out per frame**: files are read and pictures drawn once, on a thread.

No file format change. How it works is in `docs/areas/starter-library.md`, including how it differs from Favorites and the Asset Manager.

## Not in this PR

- Ready-made project templates, as above.
- Replacing a type the project has changed with the library's.

## Checks

- [x] `cargo fmt --check`, clippy and `cargo i18n check`
- [x] The 8 new window tests
- [x] The 18 new engine tests
- [x] The full test suite, with no failures. The window tests that touch the ribbon and Insert were rerun after the last commit, not the whole window suite.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9mswfzzGHhiBbjubb
