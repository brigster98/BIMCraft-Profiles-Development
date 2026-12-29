<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1196.** The diff here includes its commits until it merges.

## In short

Two kinds of dimension have grips now: the ones you place (#1230) and the blue numbers that show when you select a wall (#1196). Each did something the other didn't.

With this, both work the same way. A click on a grip goes through every line of the wall in the order they stand, its layers too. Tab names the next line and turns it blue before a click takes it. A grip dragged onto a wall takes the line that Prefer names, and Tab reaches the others.

![Both kinds of grip side by side, a selected wall on the left and a placed dimension on the right: at rest, after one and three clicks, with Tab, and dragged over the wall. Each step lights and names the same line](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dimension-grips/grips-together-light.png)

<details><summary>In the dark theme</summary>

![The same steps in the dark theme](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dimension-grips/grips-together-dark.png)

</details>

## What changes

- **On a placed dimension.** A click on the grip used to go through a wall's centre, faces and core faces. Now it goes through all its lines, side to side and round again, as #1196's does. With the pointer on the grip, Tab shows and names the line a click will take; the dimension stays as it is until the click. The line is named while the grip is dragged too: the grips go with it, and only that line turns blue, not the whole wall.
- **On a temporary dimension.** A grip dragged onto a wall took the line nearest the pointer. Now it takes the one Prefer names, wherever the pointer is over the wall. Prefer is on the Options Bar while a wall is selected. The wall's own drawn line turns blue, in place of a strip beside it.
- **Prefer and #1196's memory.** Each keeps its own job: Prefer decides what a drag takes, and the line last picked still decides where the next selected wall's dimensions open.
- Where two lines of a wall lie in one place, such as a core's face on the centre line, it goes by the name Prefer gives.
- **With a second view open**, a click on a selected wall's grip or number in the active view is still the grip's. It used to pick the wall behind it. Only the active view shows the temporary dimensions now; before, a number clicked there couldn't be typed over, because the other view took the keyboard.
- Doors and windows keep their order on a placed dimension: centre, then the two sides.
- No change to the file format. Moving the pointer builds nothing.

## Not in it

- The grip that sets a witness line's gap, and Delete Witness Line, stay with placed dimensions: a temporary one has no gap to keep, and always has two ends.
- The end on the selected wall itself, and the ends of its length, still go to the line nearest the pointer: they can't leave their wall.

## Checked

The window's tests round dimensions, grips, Tab, walls, sketches and docked views pass (727), and so do the engine's round dimensions (64). New ones cover a wall's lines in order, Tab on a placed grip, a temporary grip dragged by Prefer, a drag right after a click, and a second view open. Clippy, formatting and the translation check are clean. Tried by hand, and looked at in light and dark. The full CI passed on every Linux and Windows job at 9a4b86c0, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52356773877). It doesn't show green because its macOS jobs didn't finish. Main (#1279) has been merged in since; [a full run on it](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fpr-1255) is going.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9THzwg3t767GbRUUB
