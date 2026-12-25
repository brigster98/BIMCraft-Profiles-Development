<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

In the Family Editor's plans and elevations, turning the wheel zoomed about the middle of the view, so the corner you were pointing at slid away and every zoom needed a pan after it.

Now what is under the pointer stays under it, zooming in or out, as it already does in a project's plans and in the family's own 3D view.

Fixes #1141. It also carries #1122's one commit, so the checks can run.

## Good to know

- One small change in `zoom_and_pan` (`editor/views.rs`), which every flat view of a family shares: floor and ceiling plans and the four elevations, also while Zoom In Region is waiting for its rectangle.
- At the closest or farthest zoom, another turn of the wheel moves nothing.

## Checked

- A new test points at a corner of a box and zooms in and out in a plan, a ceiling plan and an elevation. It failed before the change. A second one does the same in a window wider than a view's drawing is made.
- The desktop's tests pass, except one graphics test (a section box's caps) that fails the same way without this change on the machine used. It was tried by hand in the window in a plan and an elevation.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6JpRtPC9m8KFNZD6k
