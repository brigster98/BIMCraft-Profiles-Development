<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1040.** The diff here includes its commits until it merges.

## In short

#1040 adds downspouts that hang from a gutter and stand against the wall behind it. Trying them on whole houses turned up a few faults. The main one is what happens when a wall moves: if a locked dimension moved the wall, the downspout still counted it as its own, even with the wall no longer behind it. And once a roof can follow its walls (#971), a downspout would slide along the eave each time its wall moved.

With this PR a downspout keeps its distance from the roof's corner, and it lets go of a wall that has moved away and says so. A click in the overhang past the end of a wall puts the pipe on the wall instead of in mid-air.

The Gutter and Downspout tools also light the eave under the cursor about three to five times faster on a large house, so they feel like the other tools.

## What changed

- **Staying in place:** locked and equal dimensions now settle before fascias, gutters and downspouts follow what they hang on, so a wall moved by a lock counts in the same command. A downspout is carried by the corners of the roof's footprint, not by the ends of the gutter's run. On this branch the two give the same place. They differ once an eave can reach less far than its footprint, as in the roof PRs up to #971.
- **Past the wall's end:** a downspout asked for in a corner's overhang stands just inside the wall's end. One told to have no wall, or far from any wall, as on a porch, stays where it was put.
- **No room:** the note that a pipe runs into its wall now shows for a worked-out distance too, not only for a typed one.
- **Speed:** both tools read the profile outlines the model already keeps, and a gutter's outlet is worked out once for the gutter, not once for each eave.
- **Properties:** a picked gutter has the type card at the top, as other elements do. A gutter or fascia type with no material says "As its roof".
- **Icon:** the large Gutter icon shows an open trough on its board.
- **Docs:** `docs/areas/levels-walls-roofs.md`.

Mean time for one frame while hovering in a 3D view, over a house of 1,443 elements (release build, three runs each, on a cloud machine with our other open PRs merged in):

| Tool | Before | After |
|---|---|---|
| Gutter | 13.8 ms | 4.3 ms |
| Downspout | 24.3 ms | 4.7 ms |
| Fascia, for comparison | about 3.8 ms | about 3.8 ms |

## When it meets the roof PRs

Whichever of this and #971 lands second should run `pick_walls::follow` before the fascia, gutter and downspout steps in `engine.rs`. We have built and tested the two together that way: the downspout stays put when its wall moves.

## Screenshot

A picked gutter, with its type card in Properties:

![Gutter type card](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/downspout-fixes/gutter-type-card.png)

## Tests

New tests cover a downspout letting go of a wall that a lock moves away, one asked for past a wall's end, one with no room, and the hovers working no outline out again.

Still running on this commit: the full engine and window suites. This stays a draft until they pass.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF5Mc5HTVYs6Ege3Lyg
