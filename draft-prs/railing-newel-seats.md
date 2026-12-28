<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1209.** The diff here includes its commits until it merges.

## In short

Today the newel at the foot of a stair always stands on the first tread, and a turned baluster always grows at its top block as the rail climbs. Many stairs are built the other way: the starting newel stands on the floor in front of the first riser, and the balusters' lower blocks grow, so the turnings climb with the stair.

This PR lets each railing say what its starting newel stands on, the floor or the first tread, and how far its landing newels run down past the landing. Each kind of baluster says which of its blocks takes up the difference in height.

The payoff: the newels and turnings line up as they are built, without a family for each height.

## Pictures

![A starting newel on the floor in front of the first riser, and balusters whose turnings step up with the rail](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-newel-floor.png)

The starting newel stands on the floor against the first riser, and the turnings climb with the rail.

![The same stair with the newel on the first tread and the turnings level on each tread](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-newel-tread.png)

The same stair the other way: the newel on the first tread, and the top blocks growing.

## What changes

- **`newel_seat`** on a railing along a stair: `floor` (a new one's) or `tread`. On the floor, the newel's back is against the first riser and the rail runs on to its middle.
- **`landing_drop`** on a railing: how far its newels at landings run down below them, up to 3000 mm.
- **`grows`** on a post or a baluster shaped by a family: at its `bottom` (a new one's) or its `top`. The turning keeps its length either way.
- **Properties** has the first two on a railing, and **Edit Railing** has "Longer balusters grow at".
- A starting step the newel could stand on isn't a stair tool yet, so it isn't offered here.

## Kept between redraws

Each baluster height is one shape, kept until its family changes, as before. Growing at the bottom moves the same shapes, so turning the camera builds nothing.

## Files

The file format goes to 49. A railing in an older file keeps its newel on the tread and its balusters growing at the top, so nothing in it moves.

## Tests

The tests cover both seats, the drop and its limits, both ways of growing, and an older file opening as it was drawn. The stair and railing tests pass.

The full CI passed on every Linux and Windows job at 6f59f66b, #1221's last commit, which holds all of this one, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52238365431). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
