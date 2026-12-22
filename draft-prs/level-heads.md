<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

In a section or an elevation, a level's name and height always stand at the right end of its line. When two levels are close together, their names print on top of each other and neither can be read.

This lets a level type put its heads at the left, the right or both ends, and lets each view turn either end on or off for one level. A head can also be stepped clear of its neighbour with a jog: one click adds it, and two points on the line move it.

The level itself never moves, and a jogged head still reads its true height. Existing drawings look as they did.

## What it adds

- **Level type, Heads**: left, right (as today) or both.
- **A tick box at each end** of a selected level's line shows or hides that head, in that view only. Set back as the type has it, it follows the type again.
- **A jog**: a button on the line steps the head clear of the others at that end. One point slides where the step starts, the other moves the head up, down and along. Dragged back level, the jog is gone.
- **Several levels at once**: Add Jog spreads heads that overlap, always in the levels' height order.
- The same from the right-click menu (Show Level Head, Add Jog, Remove Jog), from Properties, and as one command, `level_head`.
- **Sheets**: a placed section or elevation keeps its drawing and title where they are when its heads take more or less room.

Jogs are kept in millimetres on paper, so they hold at any scale. The 3D view's level heads are unchanged, and nothing jogs by itself. After a change of scale, heads that were clear can touch again.

## Screenshots

Two close levels before, and after one jog:

![Two level heads printed on each other, and the same two clear of each other after a jog](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/level-heads/before-after.png)

A selected level with a head at both ends and a jog at the right, with its tick boxes and the jog's two points:

![A selected level in a section with heads at both ends](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/level-heads/light-ribbon-4-both.png)

Three close levels selected, before Add Jog: each tick box and jog button stands clear of the others, and the one under the pointer lights its level's line:

![Three close levels selected, their tick boxes stepped clear of each other](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/level-heads/light-ribbon-6-close.png)

## Tests

New: 17 engine tests in `crates/core/tests/level_heads.rs`, 7 window tests in `crates/ui-egui/src/tests/level_heads.rs` and 2 in `levelheads.rs`. They cover both ends for every marker, per-view heads, jogs, several levels jogged at once in any order, and a placed view staying still when a level's type or name changes or a level is deleted.

On this commit:

- Engine: 4,890 passed, the hostile-input sweep included, and 339 in `crates/core/tests`.
- Desktop: 3,118 passed. One failed, `the_card_draws_a_section_box_s_caps…`, which needs a real graphics card and can't run on the machine used.
- Clippy (1.100, `-D warnings`), formatting and `cargo i18n check` are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5mTn1FAWcmFde3HDJ
