<!-- claude-projects-attribution: {"github_login":"brigster98"} -->


**Depends on #1263.** The diff here includes its commits until it merges.

## In short

Today, to take a wall up to its roof, run a dormer's roof into the main one or paint a wall, you go to a plan or the 3D view. In an elevation, where the walls, the roofs and the paint are all in front of you, the tools send you away.

Now Attach Top/Base, Join Roofs, Paint and Remove Paint work in sections and elevations. What a click would take lights under the cursor. Paint stays in the elevation you are in, rather than opening the 3D view.

![A wall selected in an elevation, and the roof its top will follow lit under the cursor](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/elevations-followups/attach-lights-the-roof.png)

![A wall painted in an elevation, its brick courses drawn there at once](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/elevations-followups/painted.png)

## What changes

- **Attach Top/Base**: a click takes the roof or the floor under the cursor, by a line of it or anywhere on it. Anything else says what to pick, and the tool goes on.
- **Join Roofs**: a click takes the roof the selected one can run into. A roof that can't be joined doesn't light.
- **Paint and Remove Paint**: a click paints the face the view shows there. That is one side of a wall, a roof or a floor, and one face of a component. Where a section cuts something it shows no face, and a click there says so. From a plan, Paint still opens the 3D view.
- **After a click of Paint** the status bar says what was painted. These views draw a material's surface pattern and not its color, so for a material with no pattern it says that a 3D view shows it. Clicks can follow each other quickly: one made before the view has drawn the last paint waits for it.

## How

A section's picture already knows which triangle is under each pixel. It now also says which paintable face that triangle belongs to, by the same rule the 3D view uses, so both paint the same face. The clicks run the commands the plan and the 3D view run. Nothing new is worked out while the cursor moves over the picture. No file format change.

## Not in this PR

Dragging a sweep's ends in elevations comes next.

## Checks

New tests attach a wall, join a roof and paint and unpaint a wall and a component in an elevation, paint the inside of a wall from a section, find no face on a cut, and click faster than the view draws. The nearby window and engine tests, Clippy and the translation check pass. The full CI passed on every Linux and Windows job at 2dc3d959, #1267's last commit, which holds all of this one, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52432717926). It doesn't show green because one macOS job never got a machine; the other passed. Main (#1279) has been merged in since; [a full run on it](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fpr-1267) is going.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6w9DxPsLTt2CKzqLr
