<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
<!-- branch: claude/railing-post-kinds ; PR #1278 ; title: Railings: more than one kind of post, such as a bigger starting newel -->

_Draft: it works, and the long tests are still running._

**Depends on #1221.** The diff here includes its commits until it merges. This one's own change is its last two commits.

## In short

A railing type has one kind of post. A colonial stair often starts with a bigger newel than the ones at its landings and its head, and today only its family can differ, not its size, height or material.

A type can now have more kinds of post, each with places of its own: the start, the end, the landings or the corners. The usual post stands everywhere else, so existing railings don't change.

## Pictures

![A stair with a landing, its starting newel wider and taller than the others](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/post-kinds.png)

One railing, two kinds of post: the starting newel is bigger than the three others.

![Edit Railing with a second kind of post picked, and boxes for where it stands](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/post-kinds-window.png)

A second post in Edit Railing, with where it stands.

## What changes

- A post in a railing type may have `stands`: any of `start`, `end`, `landings` and `corners`. It stands only there, with its own shape, size, family, height and material. Without `stands` it is the usual post, and a type has one at most.
- In Edit Railing, + Post adds a second kind once there is a usual post. It starts as a copy of that one, at the foot of the stairs, and boxes say where it stands.
- Balusters and panels are spaced from each newel's own face, and the newel on the floor keeps its back to the first riser whatever its size.
- Where two kinds would run into each other, one stays: the one at the start or the end of the railing.
- A post taken out or moved by hand stays that way when another kind takes its place.
- A post added by hand is the usual kind unless another is named.
- What each railing builds is kept as before, so turning the view builds nothing again.
- File format 59. An older build refuses a type with two kinds of post, so it says the file is newer. Older files need no change.

## Not in it

- `start_family` and `end_family` still work as they did. They can't be used at a place another kind of post has.

## Checked

- New tests: a bigger newel at the start, at corners, at landings and at the end, on the level and on a stair with a landing; a starting newel with no other posts; two kinds too close together; posts added, moved and taken out by hand; what is refused; and the window.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
