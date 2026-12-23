<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1045.** The diff here includes the commits under it until they merge.

## In short

A plan prints each room's name, number and area in one fixed way, and a room tag has one text size for all it says.

Now a tag type's lines can each have their own text type, so a room can read its name large with the area small under it. Room Name, Number and Area is what a new project tags rooms with, and Room Name and Area is there to pick. A tagged room no longer prints its built-in label as well.

![Rooms tagged by both types, one left untagged, and one that isn't enclosed](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/room-labels/room-labels.png)

## What it does

- `text_type` on a part of a tag type that starts a line. The Tag Type window has a drop-down for each line. Renaming a text type keeps these, and one in use can't be deleted.
- The built-in label gives way to any tag of the room in that plan, shown or hidden. Untagged rooms look as they did, and Visibility/Graphics has a Label row under Rooms.
- A room that isn't enclosed still says so, under its tag, and its tag leaves the area blank.
- Tab over a room's tag steps to the room, and Select Room is in the tag's right-click menu.

## Good to know

- A tag type that says the name alone takes the built-in number and area off the rooms it tags, since the tag stands for the label.
- With tags turned off in a plan's Visibility/Graphics, its tagged rooms say nothing there. Turning off Rooms > Label also turns off the "not enclosed" warning.
- Areas in tags follow the project's Area format: its decimals, symbol, rounding and grouping.
- An older version opens such a project and leaves each line's text type out, so the tag reads in one size there.

## Tests

Run on the top of the stack (the joined windows branch), which holds all of these slices:

- Engine: 4,951 passed, none failed, and 322 longer whole-program tests passed. The sweep of bad input over every command passed too.
- Desktop: 3,139 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Two small fixes to material tags came after the full engine run. The 52 tests of material tags, joined windows and wall layers passed with them.
- This branch alone: 142 engine tests of tags, rooms, text and translations passed, none failed, and the desktop and its tests build.
- Clippy, formatting and the translation check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
