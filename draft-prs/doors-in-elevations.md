<!-- claude-projects-attribution: {"github_login":"brigster98"} -->


## In short

Today a door or a window can be placed in a plan or in the 3D view. In an elevation, where you set how high windows sit and line up their heads, the tool says to go somewhere else.

Now Door and Window work in sections and elevations. Point at a wall and the opening shows there before you click. A window follows the cursor up and down, says its head and sill heights, and settles level with a neighbour's head or sill, with a dashed line to it. A door stands on the floor of the story you point at.

Components that go on a face can be placed on a wall there too, with Place on Face.

![A window being placed in an elevation: its head lines up with the window beside it, and both heights are shown](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/elevations-followups/window-level-with-its-neighbour.png)

![A door being placed on the second story of an elevation, in the dark theme](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/elevations-followups/door-on-level-2.png)

## What changes

- **Door and Window** take a wall that faces the view. On a wall seen end on, or one the section cuts across, a click places nothing and says why. The same goes for a click far off every wall, in the 3D view too; one just off the wall still places it.
- **A window's height**: its middle follows the cursor. Near its type's usual sill above the story, or near the head or sill of another door or window, it takes that height exactly. The other one can be in the same wall or in another wall the view shows, but not behind one. Otherwise its sill is a round number (10 mm, or a whole inch in feet and inches, finer zoomed in). Snaps Off turns all of that off. It never leaves the wall.
- **A door** stands on the story under the cursor, or on the one the wall starts on where the wall is too low above it.
- **Place on Face** puts a work plane-based family on the face under the cursor. Other components still go in a plan or the 3D view, since they stand on what is under them; for a family that could go on a face, a click says to choose Place on Face.
- **Space** flips a door or a window being placed in these views. It does now in the 3D view as well, where the status bar already said so.

## How

The 3D view's own hover and click for Door and Window are gone: they moved to the one entry of the tools that pick by a view's camera (`orbit/by_camera.rs`, from #1241). How high an opening stands is worked out in the core (`opening_heights.rs`), and the click runs the same `door` or `window` command with `level` and `sill`. The heights a view's windows can take are found once and kept until the model changes, so moving the cursor doesn't look for them again. No file format change.

## Not in this PR

Attach, Join Roofs and Paint in elevations, and dragging a sweep's ends there, are in #1266 and #1267.

## Checks

New tests place doors, windows and a face family in an elevation and in a section, and try the heights in the core. The nearby window and engine tests, Clippy and the translation check pass. The full CI passed on every Linux and Windows job at 2dc3d959, #1267's last commit, which holds all of this one, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52432717926). It doesn't show green because one macOS job never got a machine; the other passed. Main (#1279) has been merged in since; [a full run on it](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fpr-1267) is going.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6w9DxPsLTt2CKzqLr
