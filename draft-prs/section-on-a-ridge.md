<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A section drawn exactly along a roof's ridge should show the roof cut once. When the house stands at certain angles, the cut came out in two or three pieces end to end, with stray joint lines between them.

After this PR it is one cut at any angle.

This is also why `a_section_a_hair_off_a_ridge_cuts_the_roof_once` fails on main's Windows job ("3 where 2 was expected").

## The cause

After turning, the ends of a line on the ridge are off it by a rounding error, one to the left and one to the right. The line then seemed to cross from one roof face to the other partway. It isn't a Windows bug: of 960 straight lines tried on Linux (240 angles), 25 came out in pieces. We think Windows rounds sines and cosines slightly differently and so meets it at one of the angles the test uses.

## What it changes

`view3d::crossings`: a corner within a millionth of a millimetre of the line counts as on it, so a line along an edge crosses nothing there, and a line through a corner still pairs off. Nothing is stored and nothing is drawn more often.

## Tests

- The failing test has four more angles, all of which failed on Linux before the fix.
- `view3d::tests::a_line_along_an_edge_crosses_nothing_there_and_one_through_a_corner_pairs_off` is new.
- 1,565 roof, wall, slab, section, plan and 3D tests pass on Linux; clippy, format and catalogs are clean. Not run on Windows here: this PR's own Windows job shows that.
