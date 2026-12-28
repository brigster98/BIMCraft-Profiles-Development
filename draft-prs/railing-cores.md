<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1218 and #1215.** The diff here includes their commits until they merge.

## In short

One stair can already climb a whole building, standing again on every floor. Its railing can't follow: it is drawn as if the floors weren't there, so it cuts across the flights and falls back down between storeys.

A railing now goes up a stair core in one piece. On the side of the well it turns round at each floor and climbs on. On the other side, where people walk through to the doors, there is one for each storey. At the top floor the guard goes on round the opening the stair leaves.

The payoff: a guard and handrails for a core of any height come from one click, and a change to the railing type shows on every storey.

## Pictures

![A stair core of three storeys, its guard turning round the well at each floor and a handrail along the walls](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-core-whole.png)

One guard from the bottom to the top, and a wall handrail for each storey.

![The top floor, the guard going on across the opening over the flight below](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-core-top.png)

The top floor: the guard closes the opening, and the handrail ends with the stair.

## What changes

- `railing` on a multistorey stair makes one railing on the side of the well and one for each storey on the side people cross.
- A stair made a storey taller gets a railing on the new storey. One made shorter loses the railings above, and an undo brings them back.
- `close_top` takes the guard round the opening at the top floor. It is on for a multistorey stair, and a check box in the railing's Properties.
- Each floor's plan shows the railing in the storeys it sees, as it shows the stair.
- `stair_storeys`, which makes a multistorey stair a stair for each storey, gives each its own railings.
- Brackets, caps and posts find the rail over them at their own height, so nothing on one floor is fitted to a rail on another.
- File format 54. An older build would draw each storey's railing up the whole stair, so it says the file is newer. Older files open unchanged.
- What is kept between redraws is unchanged: the railing's shape is made again only when it, its type or its stair changes.

## Checked

- New tests: a core of three storeys, its railing climbing without a fall, the turns at the floors, the closed top, every floor's plan, a storey too low for its flights, a storey more, two fewer, and the storeys made stairs of their own.
-
- The full CI passed on every Linux and Windows job at 6f59f66b, #1221's last commit, which holds all of this one, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52238365431). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
