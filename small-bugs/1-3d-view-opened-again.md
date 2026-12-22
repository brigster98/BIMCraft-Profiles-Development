<!-- title: Fix the 3D view staying at "Building 3D view..." when it is opened again -->
## In short

Open a model's 3D view, let it draw, then press the 3D view button again. The view greys out, says "Building 3D view..." and never comes back until something in the model changes. Closing and reopening the view doesn't help.

With this PR the view comes back, straight away, from the picture it already had.

![Before: the sample house, after pressing the 3D view button a second time.](https://raw.githubusercontent.com/brigster98/bimcraft-profiles-development/pr-assets/small-bugs/3d-view-stuck.png)

Before: the sample house, after pressing the 3D view button a second time.

## The cause

Opening the view clears its camera, so `Orbit::prepare` asks the worker for a job that only has to stand the camera over the model. The line that starts the worker ran only when the scene, its mesh or a compaction was out of date. With all of them current, the job was queued and nothing started it.

## What it changes

- `Orbit::prepare` starts the worker whenever a job it asked for hasn't come back (`fitting`).
- `Orbit::in_background` lets a test use the real worker. The tests otherwise build the scene where it is asked for, which is why none of them saw this.

## Tests

`the_3d_view_opened_again_over_a_scene_already_made_comes_up`, written first and seen failing.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF63MVn1KDMUUFxGtuX
