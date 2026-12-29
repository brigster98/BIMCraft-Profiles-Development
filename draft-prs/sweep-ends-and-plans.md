<!-- claude-projects-attribution: {"github_login":"brigster98"} -->


**Depends on #1266.** The diff here includes its commits, and those under it, until they merge.

## In short

Today a wall sweep's ends can only be dragged in the 3D view. And once a sweep or a fascia is picked, the tools that change it stop working when you open a plan.

Now the ends drag in sections and elevations too, where you see how far along the wall they go. In a plan, a sweep picked in another view stays picked and shows as a line along its wall. There you can click other walls to run it round the house, or click an end to return it into the wall. A fascia works the same way along its roof's edges.

![A sweep's end being dragged along its wall in an elevation, its distance from the wall's end shown](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/elevations-followups/sweep-end-dragged.png)

![Add/Remove Walls in a plan: the sweep picked is lit along one wall, and the wall under the cursor lights where a click would run it](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/elevations-followups/sweep-walls-in-plan.png)

## What changes

- **Dragging an end** in a section or an elevation moves it to where the cursor is along the wall, on a curved wall as well. An end shows its grip only on a wall that faces the view. Esc during the drag puts it back, in the 3D view as well.
- **Add/Remove Walls** in a plan lights the face the sweep would run along, or lights it in the error color where a click would take the sweep off.
- **Add/Remove Walls** in a section, an elevation or the 3D view lights the sweep itself before the click, the same two ways. Where the sweep would go on the side of the wall a section or an elevation doesn't see, the click changes nothing and says so.
- **Modify Returns** in a plan marks the end nearest the cursor and turns it back into the wall, or cuts it straight.
- **Add/Remove Segments** of a fascia in a plan lights the roof's edge under the cursor, whether or not the plan draws the roof.
- A plan no longer shows the wall's own end grips and length while a sweep on it is picked.
- In every view, a click of Add/Remove Walls on empty space no longer acts on the wall the cursor passed last. It says to click a wall.

A new sweep or fascia still isn't placed in a plan, which doesn't say how high it goes.

## How

The tools go through the same entry as in the 3D view and in elevations (`orbit/by_camera.rs`): a plan gives it a camera that looks straight down (`render::plan_camera`). The drag of an end is one function for the 3D view and the elevations; each only says where along the wall the cursor is. Where a sweep runs seen from above comes from the core (`sweep_ends::plan_lines`). The commands are the ones already there. No file format change.

## Checks

New tests drag an end in an elevation, and see that one seen from behind or end on has no grip; run a sweep onto a wall and off it, return an end, and add and take off a fascia's edge in a plan. The core's are for a line across a straight and a curved face, the plan's lines and its camera. The nearby window and engine tests, Clippy and the translation check pass. The full CI passed on every Linux and Windows job at 2dc3d959, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52432717926). It doesn't show green because one macOS job never got a machine; the other passed. Main (#1279) has been merged in since; [a full run on it](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fpr-1267) is going.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6w9DxPsLTt2CKzqLr
