<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Draft: it works, and [the full tests](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53155951270) are still running in our fork._

## In short

Today a plan paints a white patch over every door and window. On an area plan, or a plan with room colors, the color stops at each doorway and leaves a white block. Flooring stops there too.

With this PR, the wall is cut away at its openings and nothing is painted in its place. An area's color covers everything inside the area, and flooring runs through a doorway.

Area plans print clean, with no white blocks to explain.

## Before and after

![The same area plan twice: white blocks at the doors and windows, and the color running through them](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/plan-openings/before-after.png)

## What it does

`render/gaps.rs` finds the gaps that doors, windows, voids and upright reveals leave in each cut wall. The wall's fills, layers, framing and outline are cut by them, where a patch of paper used to cover them.

- **Doorways:** area colors, room colors and flooring show through.
- **Windows:** the wall goes on under the sill, so it still hides the flooring. Area and room colors are laid over it, since they lie over the building.
- **Ceiling plans**, and doors in glazed (curtain) walls, keep their openings covered, as before.
- **Phases:** where a new door or window replaces one taken down, the infill and the old one's lines are cut by the new opening.
- **Floor edges:** where a floor stops inside a wall, its edge now shows as a line across the doorway. The patch used to hide it. The sample house's front door has one.
- **Picking:** an opening's gap is kept as an unseen shape under everything, so a click in it still takes the door or window, and Tab still reaches the wall.

Nothing is stored, so the file format doesn't change.

This changes `render.rs` and `render/again.rs`, as #1428 does. Whichever goes in second is fitted to the other.

## Speed

A plan drawn again after an edit keeps the gaps of the walls it doesn't redraw, and matches the plan drawn whole (tested, pixel for pixel). Drawing a whole furnished floor from nothing takes about 0.4 s both on main and here (core at opt-level 1).

## Tests

`crates/core/tests/plan_gaps.rs`: flooring and colors through doorways and windows, room colors measured at wall centers, compound layers at each detail level, doors in curved walls, replaced doors and windows, edits that change a colored room far from its windows, and picking in a gap. Two older tests change with the behavior: a door's gap now shows the floor's color, and a room's color is also laid over a window's sill.

[A full run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53155951270) of this version is still going in our fork. The one before it, ahead of the last fixes, [passed every Linux job](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53082636023). On Windows its core tests reached the job's time limit with 7,039 of 7,151 done and none failed, and the rest passed. macOS is untested so far, because no machine was free.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF95wMSPDKYV11siJfr
