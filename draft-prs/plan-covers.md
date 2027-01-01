<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
_Draft: it works. It goes in after #1341 and #1396, and will be fitted to them and measured again once they are in._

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

A plan first asks, of boxes alone, what has something lower under it, and works out an outline only for that. What a family's shape covers is kept with the shape from draw to draw, and a plan drawn again after an edit redoes only what changed.

Release build, Linux, 4 cores, `main` and this branch run in turn three times, in ms: the middle median, and the slowest of all runs in brackets.

| | | main | this PR |
| --- | --- | --- | --- |
| A storey of 4,320 pieces of furniture, chairs under tables, on boards | whole | 101.6 (115) | 133.8 (156) |
| | after a chair moves | 13.1 (19) | 12.9 (19) |
| | after a table moves | 13.0 (15) | 12.8 (17) |
| | after a wall moves | 15.1 (17) | 15.0 (20) |
| As much furniture, nothing under anything | whole | 96.3 (108) | 102.7 (129) |
| | after a chair moves | 12.3 (17) | 12.6 (19) |
| | after a table moves | 11.7 (13) | 12.4 (17) |
| | after a wall moves | 15.0 (19) | 15.6 (20) |
| 360 pieces and 240 imported meshes of 20,000 triangles | whole | 9.0 (10) | 33.1 (36) |
| | after a chair moves | 3.6 (5) | 4.6 (5) |
| | after a table moves | 3.6 (5) | 4.6 (5) |
| | after a wall moves | 4.7 (6) | 9.9 (11) |
| | after a mesh moves | 4.0 (5) | 5.1 (6) |

Before this round the three whole draws took 167, 127 and 144 ms. What is left is finding where each line goes under an outline, which a mesh has many sides of.

`cargo run --release -p bimcraft-core --example plan_covers` measures it.

## Tests

`plan_cover_tests.rs`: that a plan with nothing under anything works out no covers, counters, holes, glass, see-through overrides, things over the cut plane, a chair under a table placed in either order, detail lines, sinks, symbols, solid fills, platforms, stairs, low walls, and edits that move or remove a cover. Two older tests change with the behaviour: a floor's hole under a solid grate is hidden by the grate, and a floor whose edge is under the walls isn't seen from the storey over it.

Every Linux and Windows job passes in [a full run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53182702259) in our fork; macOS's core job got no machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6tvmTWtFWZzk7fvjN
