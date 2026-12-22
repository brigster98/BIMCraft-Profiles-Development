<!-- title: Wall Sweep: no stray lines in the preview -->
## In short

Before you place a wall sweep, a grey preview follows the cursor along the wall. With a curved profile, such as a cornice, the preview also throws stray lines over the view, in starbursts at the wall's corners.

With this PR the preview is a clean grey shape with nothing outside it.

![Before: stray lines at both ends of the sweep to come.](https://raw.githubusercontent.com/brigster98/bimcraft-profiles-development/pr-assets/small-bugs/sweep-preview.png)

Before: stray lines at both ends of the sweep to come.

## The cause

The preview painted each triangle as a polygon of its own, and the edge smoothing pushes a polygon's corners out along its edges. On a triangle a hair wide and hundreds of pixels long, which a rounded profile is full of, the corner lands far outside the triangle.

## What it changes

- The preview is painted as one mesh, the way the 3D view already paints a room.

## Tests

`a_needle_of_a_curved_profile_paints_inside_itself`, written first and seen failing.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF63MVn1KDMUUFxGtuX
