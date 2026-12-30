<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

Fixes #1277.

## In short

A stair's steps are counted from the finished floor, but the stair itself stands on the slab under the finish. Raising its base to the finished floor left it hanging in the air by the thickness of the finish.

A stair now has **Extend Below Base** in its Properties. Type 150 and what carries the stair goes on down 150 mm to the slab. The steps, the risers and the plan stay as they are.

![Before, above, and after, below: a stair raised to the finished floor, its foot now down on the slab](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/issues-1230/stair-foot.png)

## What it does

It works for every kind of stair: a concrete slab, closed or cut stringers, a carriage down the middle, steel pans, winders, curved and spiral stairs with their post, and a stair with no type. Sections, the 3D view and IFC all show it. A stair through several storeys goes on below each floor it stands on.

When the slab is far below, the first step goes straight down to it, and the underside of the rest stays where it was.

For agents it is `extend_below` on `stair` and `modify`, 0 to 5000 mm.

An alternative was to have the foot find the slab by itself. A typed length is plain to see and to change, and also works where the slab is in another file or not drawn yet.

One correction came with it: a stair with no type and a base offset was sent to IFC standing on its level and not on its own foot, unlike in 3D. The two now agree.

## Tests

Eleven kinds of stair, each extended by 40, 150 and 900 mm: the foot is exactly that much lower, and the top and all the steps are where they were. The underside farther up is unchanged. The stair reaches the slab in 3D and in IFC.

Kept as other stair solids are, so turning the camera rebuilds nothing.

Every Linux and Windows job of the full CI passes in our fork, run on #1315, #1316, #1317 and #1318 together: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52738430278). Its two macOS jobs were cancelled, so macOS is untested here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6m9TbD8AxyFFhca56
