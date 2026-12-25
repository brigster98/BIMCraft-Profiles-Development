<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

In a project in feet and inches, the Family Editor still thinks in millimetres in places. A formula such as `Width - 3 1/2"` is refused, a bare `3` in a formula silently means 3 mm, and while you sketch a shape you can't type how long a line should be.

With this, a family's formulas read feet and inches the way drawings write them, and while you sketch, the size of what you draw shows by the pointer and can be typed. Pick a line already drawn and its length can be typed too.

Nothing changes for metric projects' formulas, and every family already made works out the same.

It also carries #1122's one commit, so the checks can run.

![Family Types with formulas in feet and inches](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-feet-and-inches/formulas-rev-light.png)

![A rectangle's width typed while it is drawn](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-feet-and-inches/typing-rev-light.png)

![A picked line, its length by it and in the Options Bar](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-feet-and-inches/picked-bimcraft-dark.png)

## Formulas

- A formula reads `3 1/2"`, `6-1/2"`, `3/4"`, `2'-6 1/2"`, `2' 6"`, `2 ft 6 in`, and `in²`, `ft²`, `in³`, `ft³`, next to the metric units it read before (`family/imperial.rs`). Each of these was refused before, so no formula changes its meaning.
- A dash with no space before it joins, one with a space takes away: `3'-6"` is 42 inches, `3' - 6"` is 30. Right after a `*`, `/` or `^`, `Width/2-1/2"` could mean either, so it is refused with both ways to write it.
- A bare length in a formula stays in millimetres in files and commands. In a feet or inches project, Family Types and a sketch's Extrusion End and Start show it saying so (`Width / 2 + 50 mm`), and a bare length typed there gets the unit the project's other fields give it, wherever the formula tells it is a length: `Width - 2` becomes `Width - 2'`. `say_lengths` works out which numbers are lengths by what they stand with, and by what the parameter holds: in a length, `Width / 2` stays as it is; in a whole number, `rounddown(Width / 16) + 1` becomes `rounddown(Width / 16') + 1`. What it writes is read back and kept only if it is the same formula. A formula only looked at is never rewritten.
- A file with such a formula is still format 22 (unreleased); an earlier build of 22, today's `main` included, refuses the family that holds one, so that file doesn't open there. The note by `FORMAT` says so.

## Lengths while sketching a form

- The numbers of the shape being drawn show by the pointer. Digits type the first, Tab goes to the next, Enter or a click places the point, Escape gives the number up (`editor/typed.rs`).
- With one straight line picked, its length shows on it and in the Options Bar's Length box. A length typed there moves the end farther from the family's origin, and what joins it follows, so a rectangle stays one. An end that a label, a lock or EQ holds is passed over for the other.
- Depth, the snap step and an adaptive family's positions are typed in the project's units, read on Enter or when the box is left (`length.rs`).
- A value in Family Types stays as typed until its field is left, so `3 1/2"` can be typed at all.
- Edit Extrusion opens ready to pick a line; a new sketch still opens with Line.
- A new family in a feet project starts at round sizes in feet and inches.

## Not in this PR

- The boxes of a family's 2D symbols and connectors still show numbers in millimetres. A typed `3"` works there.
- In a metric project a bare number in a formula is still millimetres, whatever metric unit the project shows.

## Tests

- `family_formula_inches_tests.rs`: some 50 ways of writing feet and inches, what is refused and where, renaming a parameter, and which bare lengths get a unit, typed tight or with spaces, in feet, inches and millimetres.
- `family_typed.rs`, `family_sketch_dimensions.rs`, `lengths.rs`, `family_types_dialog.rs`: lines, rectangles and picked lines sized by typing, and formulas typed key by key in a feet project.
- The engine's unit tests: 4,896 passed, none failed. The long sweep of bad input was left to the checks here.
- The desktop's: 3,124 passed, 19 ignored, 1 failed: `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, on a software graphics driver with no card, where it fails on `main` too. That run was one commit before the last fixes; the family and length tests were run again after them and pass.
- Clippy on Rust 1.101 and `cargo fmt --check`: clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5knM6PcJ9p9pfrMZ5
