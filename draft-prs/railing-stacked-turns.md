<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A spiral stair that turns more than once round, or a stair whose third flight stands over its first, has two steps one above the other. A railing up such a stair looked for the step under it, found the lower one every time, and fell back down a whole turn, with balusters a storey tall.

A railing now keeps to the turn it is climbing, so it goes from the foot to the top in one line, on both sides, whatever the stair passes over.

## Pictures

![A spiral stair of a turn and a half before and after](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-spiral.png)

A spiral of a turn and a half. Left, before: the railing falls back a whole turn. Right, now: it climbs to the top.

## What changes

- Where a stair has several steps at one place in plan, a railing takes the one about as high as where it came from. It begins on the lowest.
- Posts and balusters stand on the same step as the rail over them.
- Nothing is stored and no file changes. A railing on a stair that never passes over itself comes out as before.
- What is kept between redraws is unchanged: a railing is worked out again only when it, its type or a host changes.

## Checked

- A new test: a spiral of one and a half turns, and three flights back and forth, each with a railing down both sides.
- The railing, stair and spiral tests. All of this pull request's own checks have passed.
- The full CI, the core on Windows included, passed on every Linux and Windows job in our fork at 3ebe719d, which holds this change together with our other railing work, before main at cd72e63d: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52202693130). It doesn't show green because its macOS jobs never started, for want of a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
