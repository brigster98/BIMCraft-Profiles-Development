<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
<!-- NOT APPROVED TO OPEN. branch: claude/fascia-first-type @ 97df5cef ; title: Fascia: start with 1x6 and 1x8, and never leave the tool with nothing to place -->
## In short

Today a new project has no fascia type, and nothing in the window makes the first one. Roof: Fascia lets you click an eave, then says to make a type; Edit Type is greyed out, even with a profile loaded.

With this change a new project starts with two plain boards, 1x6 and 1x8, so the first click on an eave places a fascia.

A project without them (an older one, or an import) is told what is missing when the tool starts, with a button that adds the boards. If it has a profile loaded, the first click makes the type from it.

## What it changes

- `crates/core/src/fascia/starters.rs` (new): the profile family Fascia Board (3/4 in thick; 5 1/2 and 7 1/4 in deep, that is 19 x 140 and 19 x 184 mm) and the fascia types 1x6 and 1x8, in the library's timber. They are our own drawing, and the profile is named in the project's language.
- The board hangs from the roof's underside, so on a thick roof it sits wholly below the roof and leaves the roof's edge bare. That is intended.
- `fascia_starters` (new command): gives a project the starter types it hasn't. A type it already has by that name stays as it is.
- With no fascia type, Roof: Fascia says so as it starts. The Options Bar has **Add 1x6 and 1x8**, the first click on an eave makes a type of the first loaded profile (one undo step with the fascia), and Edit Type makes a type and opens it.
- The Type Selector, and a placed fascia's Type, also list the loaded profiles that no fascia type carries. Picking one makes its type.
- `fascia {roof}` with no `type` takes the project's first type, and the refusal in a project with none names `fascia_starters`.
- Renaming a material that a fascia type is made of is no longer refused: the type follows the new name.
- Because a new project now has a profile family, Wall: Sweep lists the board too.
- The eave under the cursor lights even before there is a type.

## Pictures

![Roof: Fascia starting in a project with no fascia type](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/fascia/fascia-no-type-start-rev-light.png)

A project with a profile loaded and no fascia type: the note says so as the tool starts, the Options Bar adds the boards, and the eave lights.

![The Type Selector listing loaded profiles](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/fascia/fascia-no-type-profiles-bimcraft-dark.png)

The Type Selector lists the loaded profiles to make a type of (BIMCraft layout, dark).

## Checks

- New tests, in the core and through the window: a new project places a fascia at once; a project with no type is told so at the start; the boards from the Options Bar; a type from the Type Selector, from the first click and from Edit Type; a placed fascia given a loaded profile in one undo step.
- Core: 4,888 library tests and 322 in `crates/core/tests` pass. The 3 that failed in that run are fixed and pass on the final code.
- Desktop: 3,107 tests pass. The 2 that failed in that run pass on the final code. 7 more need a graphics adapter, which the test machine hasn't got.
- `hostile_params_never_panic_or_break_the_model` passes on the final code for each command this changes (`type`, `material`, `fascia`, `fascia_starters`, `fascia_modify`, `fascia_remove`), run one at a time with `SWEEP_SHARD`. The sweep of every command passes on the code just before the last commit.
- Rust 1.100 clippy is clean on the workspace, and `cargo i18n check` passes.
- Tried by hand in the running window in a new project, in an older one with nothing loaded, and in an older one with a crown profile loaded.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7qmYLsCy1T6D5XKvz
