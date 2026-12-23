<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today each tool that takes a profile builds its own list of the project's profiles: Wall: Sweep's Options Bar, a placed wall
sweep's type selector, a fascia type's Profile and a mullion type's Profile. Each also turns the text picked back into a
family and a type by splitting it at " : ".

This PR gives them one list and one picker. Every tool shows every profile, in the same order, and a pick is the family and
type that was listed, never the text split again.

The payoff: a profile whose name holds " : " can now be picked (before, a fascia type answered "there's no family `Crown`"),
and the next tool that takes a profile adds one call, not a list of its own.

## What changes

- Engine: `family::profile::choices(model)` lists every type of every profile family as a `Choice {family, type_name}`;
  `Choice::label()` reads `Family : Type`; `family::profile::named(model, label)` looks a label up, and
  `family::profile::has(model, &choice)` asks for one without the list. `walls::sweeps::profiles`, the old list, is gone.
- Window: a new module, `crates/ui-egui/src/profile_pick.rs`. `Profiles::of(&model)` has `bar` (a tool's Options Bar), `row`
  (a row of a type's properties, with an optional first entry for no profile) and `card` (a placed piece's type selector).
- The four lists above use it. The Options Bar's list is now as wide as its longest name.
- A profile stays universal: nothing filters the list by what a profile is for.
- No command, file format or model change.

## Pictures

The Options Bar's list while placing a wall sweep, as wide as its longest name:

![The Options Bar's profile list](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-picker/options-bar.png)

The same list in a fascia type's Profile row. "Crown : Big" is a profile whose own name holds the separator:

![A fascia type's Profile row](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/profile-picker/fascia-type.png)

## Tests

- `every_profile_the_project_has_is_one_choice_whichever_tool_asks` (engine).
- `tests/profile_pick.rs` (desktop): every tool lists every profile the same way; a profile whose name holds the separator
  is picked whole by every tool (failed before the change); a placed wall sweep's type selector swaps to the one picked.
- `profile_pick_looks` (ignored) draws the picker in both layouts and the three looks.
- Run on the tip: the whole desktop suite (3,106 pass; the 7 that need a graphics adapter can't run on the build machine),
  the engine's profile and wall sweep tests (43), the docs test, `cargo fmt --check` and `cargo i18n check`. The engine's
  whole suite was not run: the engine change is one list, one lookup and one function removed.

## Docs

`docs/areas/families.md`, "Picking a profile"; the module's line in `crates/ui-egui/CLAUDE.md`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6LSAQy9HTZhWRDoAM
