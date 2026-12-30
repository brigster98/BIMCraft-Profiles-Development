<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
<!-- branch: claude/railing-post-kinds ; PR #1278 ; title: Railings: more than one post in a type, each standing where you tick it -->

## In short

A railing type has one post, used all along it. If the newel at the foot of a stair should be bigger than the rest, today only its family can differ, not its size, height or material.

You can now add more posts to a type and tick where each one stands: the start, the end, the landings or the corners. They are all ordinary posts. The first one stands everywhere that isn't ticked for another, so existing railings don't change.

## Pictures

![A stair with a landing, the newel at its foot wider and taller than the others](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/post-kinds.png)

One railing type with two posts. The bigger one is ticked to stand at the start, and the other stands everywhere else.

![Edit Railing with Post 2 picked, and tick boxes for where it stands](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/post-kinds-window-2.png)

A second post in Edit Railing, with tick boxes for where it stands.

## What changes

- A post in a railing type may have `stands`: any of `start`, `end`, `landings` and `corners`. It stands only there, with its own shape, size, family, height and material. Without `stands` it is the usual post, and a type has one at most.
- In Edit Railing, + Post adds another post, named Post 2, Post 3 and so on. It begins as a copy of the first, ticked for the first place no other post has, and the boxes move it.
- Balusters and panels are spaced from each newel's own face, and the newel on the floor keeps its back to the first riser whatever its size.
- Where two kinds would run into each other, one stays: the one at the start or the end of the railing.
- A post taken out or moved by hand stays that way when another kind takes its place.
- A post added by hand is the usual kind unless another is named.
- What each railing builds is kept as before, so turning the view builds nothing again.
- File format 62. An older build refuses a type with two kinds of post, so it says the file is newer. Older files need no change.

## Not in it

- `start_family` and `end_family` still work as they did. They can't be used at a place another kind of post has.

## Checked

- New tests: a second post at the start, at corners, at landings and at the end, on the level and on a stair with a landing; one at the start with no other posts; two kinds too close together; posts added, moved and taken out by hand; what is refused; and the window.

The full CI passed on every Linux and Windows job at 396f03a6, on the new main (#1279), run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52517658819). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
