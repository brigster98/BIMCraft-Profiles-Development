<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
Fixes #1427.

## In short

Today a floor plan draws a floor's planks or tiles straight through the counters, tables and sofas standing on it, and a chair pushed under a table shows through the table top.

With this PR, whatever stands higher hides what lies under it, the way roofs already do in plans. Only the real shape hides: the floor still shows round a table's edge, through a hole and through glass. Detail lines, notes, tags and dimensions always show.

Plans read cleanly without a masking region in every family.

## Before and after

![The same plan twice: planks through the furniture, and the furniture hiding them](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/plan-covers/before-after.png)

## What it does

`render/covers.rs` gives the plan's hiding, which only knew roofs (`under_roofs.rs`), everything else that covers:

- Hides: components' solids under the cut plane, each piece by its own top; floors less their openings; stairs and ramps up to their break mark; walls, columns and beams lower than the cut plane; ducts and pipes drawn with two lines. A family that shows only symbols in plan still hides by its solids.
- Doesn't hide: see-through materials; anything a view makes see-through in Visibility/Graphics, which is how to show what is under one thing; demolished or temporary work; plants.
- Never hidden: detail lines and annotation, rooms and their colour, a family's symbolic lines, plumbing fixtures (a sink in a counter with no hole for it). Beams, columns, footings, pipes, ducts and the stairs going up are hidden by roofs only, as before.

Linked models take part the same way.

This meets #1341 and #1396, which choose whether concealed edges are left out or drawn dashed, and both change `under_roofs.rs`. They were here first, so this one goes in after them and is fitted to them: their switch decides how a concealed edge is drawn, this PR adds what conceals.

Limits: a floor doesn't hide the ground under it, as before (a table or a bench does), and a thing that is wholly covered can't be picked in that plan. A CAD drawing under a solid-filled floor shows inside the furniture on that floor, where the fill is cut out (see #1407 for CAD under floors).

Nothing is stored, so the file format doesn't change.

## Speed

Covers are found by place, and a thing's outline is worked out only when something lies under it. A plan drawn again after an edit redoes only what changed, and remembers what was wholly hidden so that it comes back when its cover moves.

Drawing a whole plan from nothing, with the core at opt-level 1:

| | main | this PR |
| --- | --- | --- |
| The sample house | 0.028 s | 0.030 s |
| A storey of the sample tower | 0.075 s | 0.088 s |
| A furnished house, main floor | 0.92 s | 1.06 s |
| The same house, upper floor | 0.93 s | 0.98 s |

## Tests

`plan_cover_tests.rs`: counters, holes, glass, see-through overrides, things over the cut plane, a chair under a table placed in either order, detail lines, sinks, symbols, solid fills, platforms, stairs, low walls, and edits that move or remove a cover. Two older tests change with the behaviour: a floor's hole under a solid grate is hidden by the grate, and a floor whose edge is under the walls isn't seen from the storey over it.

Every Linux and Windows job passed in [a full run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53064078055) in our fork; only a docs line has changed since.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6tvmTWtFWZzk7fvjN
