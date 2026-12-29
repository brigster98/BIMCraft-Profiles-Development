<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A dimension's number can be dragged to a place of its own, but nothing shows that, and it stops exactly where the mouse does. Lining several numbers up is done by eye.

With this the selected dimension's number has a grip, and it snaps as it is dragged: level with its dimension line, to the middle of its segment, back to its normal place, or in line with other numbers that were moved. A thin guide shows what it lines up with. Anywhere else, it still stays where it is dropped.

![A selected dimension's number with its grip, then dragged: level with its line, at the middle of its segment, and in line with a number moved before](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dimension-text/number-snap-light.png)

<details><summary>In the dark theme</summary>

![The same in the dark theme](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dimension-text/number-snap-dark.png)

</details>

## What changes

- **A small square grip on each number** of the selected dimension, at the end of the number farther from the witness lines. A drag of the number itself works as before.
- **What it snaps to**, within the same distance as the other alignment guides:
  - the row it stands in along its dimension line;
  - the middle of its segment;
  - its normal place, which also makes it an unmoved number again;
  - the rows and columns of other moved numbers that read the same way, up to 100 mm away on paper.
- **In plans, sections and elevations** alike.
- **While it is dragged** the number keeps the size and direction it is drawn at, and nothing of the old one is left behind. It used to shrink, and one reading up the page turned level.
- **Esc while dragging** puts the number back. Before, letting go still moved it.
- **It goes with the alignment guides' setting:** with them off, a number moves freely.
- What a number can snap to is found once, as the drag begins, so moving the mouse rebuilds nothing. The file format doesn't change.

## Checked

The engine's tests round dimensions and file formats pass (207), and so do the window's round dimensions, sections, annotations and the canvas (282; one graphics-card test fails here, as it does on main on this machine). New ones cover each snap, a narrow number's own place, putting a number back by its grip, a press that moves nothing, the grip when zoomed in, the grip beside EQ, Esc, and a section. Clippy, formatting and the translation check are clean. Looked at in light and dark, in a plan and a section. Tried by hand in plans, a ceiling plan, a section and an elevation, with straight, angular and radial dimensions. The full CI passed on every Linux and Windows job at 696319d8, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52402397045). It doesn't show green because its macOS jobs never got a machine. Main (#1279) has been merged in since; [a full run on it](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fpr-1262) is going.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9THzwg3t767GbRUUB
