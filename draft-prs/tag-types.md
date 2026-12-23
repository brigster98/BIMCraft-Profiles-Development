<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1043.** The diff here includes the commits under it until they merge.

## In short

Today every tag shows one field in one look, and you set it tag by tag. If the office wants door tags in a hexagon above the door, someone edits each one.

Now a tag can have a type, as walls and doors do. The type holds what the tag says (existing parameters, with your own words around them, on one line or several), its text type, its shape, its background and where it sits: above, below, left, right or centered. Each kind of element has a default type, so the Tag tool gives a door a door tag and a wall a wall tag. Change the type and every tag of it follows, except those you moved by hand.

A project saved before this opens with its tags exactly as they were.

![A door's tag set to Above, Below, Left and Centered](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tag-leaders/door-tag-positions.png)

## What it does

- **Tag types** (`tag_type`, `Model::tag_types`): `parts` (parameters with a prefix, a suffix and line breaks), text type, shape, solid or clear background. Edit Type on a tag opens them; the Type Selector changes the tag's type.
- **A default for each kind** (`Model::tag_defaults`). The Tag tool and Tag All use it. Tag All asks which kinds to tag. New projects start with a type for each common kind, each drawing what a plain tag draws; older projects can load them.
- **Where it sits**: Position, Gap on paper and the Orientation new tags start with. A door's tag clears the leaf and its swing. A tag dragged away gets a leader by itself, unless its type or the tag says otherwise; dragged back within 1.5 mm on paper it snaps home, and Put Tag Back does it from anywhere.
- **Nothing stored that can be worked out.** A tag at its type's place holds no offset.
- **Kept while nothing changes.** What a tag says and where it stands is kept in `Derived` for one state of the model. One plan of the sample tower (6,845 tags in the model, engine at opt-level 1) redraws in 0.6 s with tags set to Above, against 41.5 s in the first version of this and 1.5 s for tags of no type.

## Not in this PR

Tags don't make room for each other. Position is not worked out in sections and elevations. A viewport at another scale than its view's keeps each tag where the view has it. A tag type can't use a tag family yet.

## Tests

Run on the top of the stack (the leaders branch), which holds all of these slices:

- Desktop: 3,119 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Core (library tests, but the hostile sweep): 4,929 passed, 1 failed, for missing Ukrainian words. The words are in and that test passes since; only catalogs changed after that run.
- Core (the test files in `crates/core/tests`): 322 passed. One of them, `sheet_orientation`, failed at first, because the starter tag types wrote `"orientation": "horizontal"` into every new project; a type that starts level now leaves it out.
- `cargo clippy --workspace --all-targets` on Rust 1.100: clean.
- The hostile sweep (`hostile_params_never_panic_or_break_the_model`), run in 16 parts on the same stack: all 16 passed.
- On this branch by itself: clippy with Rust 1.100, `cargo fmt --check`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
