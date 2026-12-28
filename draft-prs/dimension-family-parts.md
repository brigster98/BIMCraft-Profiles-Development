<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1230.** The diff here includes its commits until it merges.

## In short

Today a dimension can measure to a window's centre and its two sides, and to nothing inside it. The same goes for a door, and a piece of furniture offers only its reference planes, in plan.

Now Tab steps into the family: past the element's own lines it goes on to the family's reference planes and to the flat sides of its solids, such as a sash, a rail or a pillow. A label by the pointer says what is lit. Without Tab, a click takes just what it did.

It works in plans, sections and elevations. The dimension follows the family as it is resized, flipped or edited. When a part is gone, the dimension lets it go and a note says so.

![A window in plan: the end of its rail is lit blue under the pointer, labelled Hung 3050 : Rail, side](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dimension-family-parts/part-window-light.png)

![A bed in plan: one side of a pillow is lit blue under the pointer, labelled Bed 1600 x 2000 : side](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dimension-family-parts/part-pillow-light.png)

## What changes

- **Tab steps on into a family.** The parts by the pointer come after the element's own lines, nearest first. In the middle of a window or a door, where a click takes the wall or nothing, the parts under the pointer come first, then its centre and sides, then the wall's other lines. Once a line is picked, only those parallel to it are offered. It works while a dimension is placed, while its references are edited, and while the middle grip of a witness line is dragged.
- **A named plane is held by its name.** Left, right, top and the like carry over when a window is given another family that has one. Other planes and solid sides belong to their own family. A plane has one spelling: given by its GUID, one with a side's name is held by the name, so it can't be measured to twice.
- **A lost line is let go, not refused.** Changing a family, or giving an element another, used to be refused when a dimension measured to something it took away. Now that line leaves the dimension, or the dimension goes when fewer than two are left, all in the same undo step. This reverses the earlier refusal, so the test that asked for it now asks for the new rule: `a_load_that_takes_away_a_measured_plane_drops_what_measured_to_it_and_one_moving_it_is_followed`. A plane tilted so that the view no longer sees it as a line is still refused. One note says how many, with Show to go to them. The command's reply lists them in `dimensions_lost`.
- **A fix of its own: a family's parts keep who they are.** Paint and cuts name a form the way a dimension does. A list of forms, planes or sketch lines given again without ids was matched by place, so with the first form deleted, the second took its identity. It is matched by what each one says now, so a painted face stays on its form when the form moves past another.
- The `dimension` command takes the same parts as `face`: `{"named": "left"}`, `{"plane": GUID}` or `{"solid": …}`.
- What a family offers is worked out once for each shape and kept, so moving the pointer builds nothing.
- The status line says that Tab steps into a door, a window or a component.
- File format 57. An older file's dimension to a plane with a side's name is held by that name from then on.

## Not in it

- Families nested in a family, round sides, imported meshes, and symbolic and model lines.
- Parts of a window or a door in a linked model.
- An edge where one cut runs through the side of another cut.
- A family whose Left, or any side, is a reference line and not a plane offers no line for it.
- Align and snapping to these lines.

## Checked

Tests go with each change. The tests round it pass: 407 in the engine and 549 in the window, sections and elevations included. One graphics test (a section box's caps) fails here, as it does on main without this. The parts, the label and the note were looked at in light and dark. Clippy 1.101 and the translation check are clean.

The full CI passed on every Linux and Windows job at 2044ffd2, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52310992463). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9THzwg3t767GbRUUB
