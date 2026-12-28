<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1213**, which stands on #1209. The diff here includes their commits until they merge.

## In short

Today a change made by hand to one post or baluster is kept by its number along the railing. Halve the spacing and the change jumps to a different baluster, some treads away. A single post can't be moved clear of a column or added where one is needed, and every landing has to be joined the same way.

This PR keeps each change with its place: the tread or landing it is on, and how far along that. It also lets one post be moved, taken out or added, with the balusters and rails laid out again around it, and one landing be joined its own way.

The payoff: a railing can follow its type nearly everywhere and still have the two or three exceptions real stairs have, and those exceptions survive later edits.

## Pictures

![Two railings of one type: the upper one as its type lays it out, the lower one with a post moved, a post added and a baluster left out](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-by-hand.png)

Above, a railing as its type lays it out. Below, the same railing with one post moved, one added and a baluster left out.

## What changes

- **Changes stay put.** A part changed by hand is found by what it is on and how far along that. If nothing is there any more, the change waits and comes back when the part does.
- **`railing_part`** also takes `move` (a post stands that far along from where its type has it) and `add` (one more post at the point nearest to where you say). Leaving a post out now gives its bay to its neighbours.
- **`railing_junction`** joins one landing apart from its type: how the rails cross it, and by which fittings. Every other landing stays as it was.
- **In the window**: Add Post Here in the right-click menu of a selected railing, in plan and in 3D; Moved Along the Railing in a picked post's Properties; and a Landings list in the railing's Properties.
- **Posts keep clear.** Two posts can't be put in one place, and none past the railing's ends.
- **A line redrawn or turned round** keeps each change where it stood.
- **`forget_waiting`** lets go of the changes whose part is gone; the command's reply lists them.
- **A host taken off a railing** takes the changes made on it along, so they never land on another.

## Kept between redraws

Nothing new is meshed: posts, caps and balusters are the same kept shapes in other places. The Landings list is worked out only while it is open.

## Files

The file format goes to 50. Each change in an older file is given the place of the part its number named, as the file opens.

## Tests

The tests cover a change staying put as the spacing halves and comes back, one waiting while its part is gone, posts moved, taken out, added and put back, one landing of two joined apart, posts kept apart, a line redrawn and turned round, older files, and the menu and Properties.

The full CI passed on every Linux and Windows job at 6f59f66b, #1221's last commit, which holds all of this one, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52238365431). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
