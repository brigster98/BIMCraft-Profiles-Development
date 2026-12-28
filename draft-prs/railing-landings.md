<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today every rail of a railing does the same thing at a landing, and every rail runs on over the posts. A handrail that stays high over a landing post, drops down a gooseneck and swells into a round cap over each newel can't be drawn, and neither can the plain kind, where each rail ends in the post.

This PR lets a railing type keep its handrail level over the landing at the upper flight's height, dropping to the lower flight just before the post. Each rail then says how it meets the posts: over them, stopping at them or passing beside them. A rail that runs over can widen to a cap over each post, made from its own shape turned round.

The payoff: the two usual house railings, over the post and post to post, come from a railing type, right in 3D, plan, section and IFC, with nothing modelled by hand at the landing.

## Pictures

![A handrail over the posts, with a gooseneck at the landing and a round cap over the newel](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-raised-caps-2.png)

Over the posts: level over the landing under a round cap on the newel, then a gooseneck down to the lower flight.

![The cap over the starting newel](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-cap.png)

The cap is the rail's own moulded shape turned round the newel.

![The same stair with each rail ending in the newels](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-stops.png)

The same stair, its rails stopping at the posts.

## What changes

- **`transition: raised`** on a railing type: the handrail crosses a landing level, as high as the upper flight has it, and drops straight to the lower flight just before the landing. A rail under it keeps the landing's own height.
- **`at_posts`** on each rail: `over` (as today), `stops` or `beside`. A post that goes up to a rail stopping in it runs past it by the post's `past` (60 mm unless it says).
- **`fitting`** on each rail: its changes of slope `eased` by curved fittings in proportion to the rail, `mitred`, or as the connection asks. Posts and balusters go up to the curve.
- **`cap`** on each rail: the diameter it widens to over each post it is level on. A sloped end with a post is levelled out over the cap first, and two posts nearer than their caps are wide, as round a narrow well, are one.
- **A railing on a closed stringer** stands over the middle of the board. Railings already in a file stay where they were.
- **Edit Railing** has a row for each, and Type Properties lists the four connections.

## Kept between redraws

A cap is one shape for a rail and size, kept until a family changes, and every post shares it. The rails and posts are built with the railing as before, so turning the camera builds nothing.

## Files

The file format goes to 48. An older build would refuse a project with a raised rail, a value it doesn't know, so it says the file is newer. An older file needs no change.

## Tests

The tests cover the level crossing, the drop, the curved and the mitred bends, rails that end in posts, caps at ends and corners and none along a flight, refusals with what to do, and narrow wells. The railing tests pass.

The full CI passed on every Linux and Windows job at 6f59f66b, #1221's last commit, which holds all of this one, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52238365431). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
