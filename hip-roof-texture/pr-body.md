<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
<!-- branch: claude/project-thread-d6y0ot ; title: 3D: a roof's texture runs along each face's own eave, so a hip roof's end faces aren't turned -->

## In short

In the 3D view, a textured roof (slate, shingles, tiles) shows its courses as rows. On a hip roof, the rows ran level along the eave on the front and back faces, but on the two end faces they ran straight up the slope, as if the roofing had been laid sideways.

The cause is a rule meant for the ground. A ground's paving is laid on the plan's own east and north, so one paving runs on unbroken over a slope, and any face flatter than 60° was treated that way. A roof at an ordinary pitch counts as flat enough, so every face of a hip took east/north: the front and back looked right only by luck. This PR keeps that rule for grounds (floors and toposolids) and lets every roof, at any pitch, lay its texture along its own face, rows along its eave.

The payoff: every face of a hip, gable or any other roof by footprint shows its courses level along its eave, in both the software picture and on the graphics card. Floors, toposolids and walls look exactly as before.

## The cause

`view3d::basis` gives a textured triangle its texture's across and up. Any face whose normal is more up than `PAVED` (0.5, a pitch under 60°) took the plan's axes, turned by the element's pattern frame where it has one. An 8/12 roof's normal is about 0.83 up, so all four faces of a hip took east/north: right on the faces whose eave runs east, turned 90° on those whose eave runs north. `gpu.wgsl`'s `skin_color` had the same test.

## What it changes

- `view3d::basis` takes the element's pattern frame as an `Option`: only an element with one (a floor or a toposolid, as `pattern_frames` lists) takes the plan's axes on a gentle face. Any other face, a roof's at any pitch, has across level along it (its eave) and up going up it, as walls already did. A flat roof is unchanged (across east, up north).
- `view3d::gpu::Mesh` sends an all-zero frame for an owner that has none, and `skin_color` reads a frame with no turn at all (sine and cosine both 0) as "use the face's own axes", which is what an owner-less triangle already got.

## Before and after

An 8/12 hip roof with the stock `roof` texture, after this PR: the courses run along the eave on the long face and on the end face alike. Before it, the end face's courses ran up the slope.

![An 8/12 hip roof, courses along every eave](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/hip-roof-texture/hip-roof-fixed.png)

## Tests

- `view3d::tests::a_hip_roofs_texture_runs_along_the_eave_of_its_end_faces_too`, written first and seen failing (the end face stayed red where it should turn blue): an 8/12 hip over the test house in a two-colour picture texture, rendered; along the east face's eave the halves alternate, up its slope they don't, and the south face is as before.
- `view3d::tests::a_roofs_courses_run_along_each_faces_eave_on_every_side_of_a_hip`: `basis` on a hip's front and east faces with no frame, and the same slope with a frame still on the plan's axes.
- The ground and wall texture tests (`a_grounds_texture_lies_in_plan_so_one_paving_runs_over_its_folds`, `a_texture_on_a_wall_runs_across_…`, `a_picture_made_a_texture_lies_on_the_floor_…`) pass unchanged.

COUNTS_HERE

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9bkjUABWkAogLi733
