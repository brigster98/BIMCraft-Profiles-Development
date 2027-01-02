<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
_Draft: it works, and is merged with `main` at 404de135 (#1341, #1406, #1439). Full tests are running on it._

Fixes #1427.

## In short

Today a floor plan draws a floor's planks or tiles straight through the counters, tables and sofas standing on it, and a chair pushed under a table shows through the table top.

With this PR, whatever stands higher hides what lies under it, the way roofs already do in plans. Only the real shape hides: the floor still shows round a table's edge, through a hole and through glass. Detail lines, notes, tags and dimensions always show.

Plans read cleanly without a masking region in every family.

## Before and after

![The same plan twice: planks through the furniture, and the furniture hiding them](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/plan-covers/before-after.png)

## What it does

`render/covers.rs` gives the plan's hiding, which only knew roofs (`under_roofs.rs`), everything else that covers:

- Hides: components' solids under the cut plane, each piece by its own top; floors less their openings; stairs and ramps up to their break mark; walls, columns and beams lower than the cut plane (not a beam drawn as its centre line at Coarse); ducts and pipes drawn with two lines. A family that shows only symbols in plan still hides by its solids.
- Doesn't hide: see-through materials; anything a view makes see-through or draws as its outline alone in Visibility/Graphics, which is how to show what is under one thing; demolished or temporary work; plants.
- Never hidden: detail lines and annotation, rooms and their colour. Beams, columns, footings, pipes, ducts, plumbing fixtures (a sink in a counter with no hole for it) and a family's symbolic lines are hidden by roofs and floors only, as in `main`.

Linked models take part the same way.

It builds on #1341: a concealed edge is left out or drawn dashed by the view's Discipline and Show Hidden Lines, whatever conceals it, and `hidden_line_tests.rs` passes as it is. A surface's pattern is not an edge, so it is never dashed. With #1439, a floor the view sees through hides nothing, and shows the drawing under it. #1396 (the hidden lines' style) still changes `under_roofs.rs`; joining the two is a few lines, whichever goes in first.

Limits: a floor doesn't hide the ground under it, as before (a table or a bench does), and a thing that is wholly covered can't be picked in that plan.

Nothing is stored, so the file format doesn't change.

## Speed

A plan first asks, of boxes alone, what has something lower under it, and works out an outline only for that. What a family's shape covers is kept with the shape from draw to draw, and a plan drawn again after an edit redoes only what changed.

Release build, Linux, 4 cores, `main` at 404de135 and this branch run in turn three times, in ms: the middle median, and the slowest of all runs in brackets.

| | | main | this PR |
| --- | --- | --- | --- |
| A storey of 4,320 pieces of furniture, chairs under tables, on boards | whole | 540 (861) | 138 (187) |
| | after a chair moves | 28.4 (37) | 24.6 (32) |
| | after a table moves | 28.5 (39) | 23.8 (28) |
| | after a wall moves | 29.6 (38) | 27.3 (35) |
| As much furniture, nothing under anything | whole | 73.0 (86) | 89.5 (105) |
| | after a chair moves | 16.9 (21) | 20.0 (27) |
| | after a table moves | 17.5 (26) | 22.3 (35) |
| | after a wall moves | 23.3 (29) | 25.6 (37) |
| 360 pieces and 240 imported meshes of 20,000 triangles | whole | 130 (164) | 50.2 (56) |
| | after a chair moves | 6.8 (10) | 7.6 (11) |
| | after a table moves | 6.7 (9) | 7.9 (10) |
| | after a wall moves | 10.2 (13) | 16.4 (20) |
| | after a mesh moves | 8.2 (10) | 8.8 (12) |
| One room | whole | 0.93 (1.6) | 1.39 (1.8) |

The crowded plans draw faster than `main` because its floors now go through this PR's search too: `main` compares a line with every edge of each floor and roof it may be under. A plan with nothing under anything takes about 17 ms more for 4,320 pieces. Moving a wall among meshes takes about 6 ms more: finding where each line goes under an outline, which a mesh has many sides of.

`cargo run --release -p bimcraft-core --example plan_covers` measures it.

## Tests

`plan_cover_tests.rs`: that a plan with nothing under anything works out no covers, counters, holes, glass, see-through overrides, things over the cut plane, a chair under a table placed in either order, detail lines, sinks, symbols, solid fills, platforms, stairs, low walls, edits that move or remove a cover, a concealed chair drawn dashed when the view shows hidden lines, and a beam that hides at Fine and not as one line at Coarse. `cad_tests.rs`: a CAD drawing under a solid floor stays hidden under what stands on that floor. Two older tests change with the behaviour: a floor's hole under a solid grate is hidden by the grate, and a floor whose edge is under the walls isn't seen from the storey over it.

[A full run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53317679830) is going in our fork on 2fe11bfaa; the 774 tests closest to plans pass locally.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6tvmTWtFWZzk7fvjN
