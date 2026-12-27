<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Pick Walls draws a floor's outline by clicking walls. Today, if you click one wall on its outside and the next on its inside, the two lines stop short of each other and the floor can't be finished: "The loop is open". The same happens when one wall was drawn in the other direction.

With this change those lines meet at the corner whichever faces they were picked on, so the outline closes by itself.

It also makes the Offset field usable in feet and inches. The space bar flips the line to the other side of the wall, so typing `1' 6"` flipped it and lost the space. A space inside such a length is now typed, and a second one flips.

## What changes

- **Corners.** Two picked lines on opposite sides of a corner end on its diagonal, which is further apart than the walls are thick. The search for the ends that belong together now reaches that far.
- **Space in the Offset fields** (Pick Walls, Walls' Outline and the drawing tools). In `1' 6"` or `6 1/2` the space is part of the length. After it a second space flips, and is taken out again. After a plain decimal number one space flips, as before.

## Tests

- 7 of the 8 new window tests fail on main without the change; the other one guards what already worked. With it all 81 sketch tests pass.
- Tried by hand in the window on a house in feet and inches.
- Format, lint (Rust 1.100) and the translation check are clean.
- Full suites, before #1202 was merged: 6,063 engine tests and 3,871 window tests pass. One window test fails, the section box caps on a graphics card, which fails on this machine without the change too. Not run here: the long bad-input sweep over every command (no command or parameter changed).
- Run again after merging main with #1202: the 11 engine tests on picked walls and 830 window tests around sketching, drawing, walls and floors pass, with the same one failure; format, lint and the translation check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6JpRtPC9m8KFNZD6k
