<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1083.** The diff here includes the commits under it until they merge.

## In short

A wall section is mostly notes that say what each layer is. Typed by hand, they go wrong the day the wall type changes.

A Material Tag points at one layer of a wall, floor, roof or ceiling, or at the face of a trim piece, and reads its material. Change the material and the tag changes.

![A Material Tag names the layer under the pointer](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tags/material-tag.png)

## What it does

- Material Tag beside Tag, in plans and sections: the layer under the pointer lights up before the click.
- `tag {material: true, at}` or `{layer}`. The tag holds the layer's own id, so it stays on its layer when others are added in front of it or the whole assembly is turned inside out.
- A click just off a wall that is cut names the nearest layer; one farther off is refused, so a tag never names a layer its line doesn't touch.
- A layer that is taken out leaves its tag blank, and Check Tags lists it.
- The starter type is a note with a line to a dot in the layer.

## Not in this PR

Gutters are not covered yet, and materials have no keynotes yet.

## Tests

Run on the top of the stack (the joined windows branch), which holds all of these slices:

- Engine: 4,951 passed, none failed, and 322 longer whole-program tests passed. The sweep of bad input over every command passed too.
- Desktop: 3,139 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Two small fixes to material tags came after the full engine run. The 52 tests of material tags, joined windows and wall layers passed with them.
- This branch on its own: 204 engine tests of tags, rooms, text and translations passed, none failed.
- Clippy, formatting and the translation check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
