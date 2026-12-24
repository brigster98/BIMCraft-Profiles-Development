<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Draft. Depends on #1091 (the 3D view's light).** The diff here includes its commits until it merges. More commits are coming: the graphics card's half.

## In short

A 3D view can be lit by a fixed light or the sun (#1091), but nothing casts a shadow: a roof's overhang, a porch or the house next door leave no mark on the wall or the ground, so a sun study can't be read.

With this PR, Graphic Display Options has a Cast Shadows tick. What stands between the view's light and a face darkens it, in Shaded and in Hidden Line, in the window, in a picture and on a sheet. Each view keeps its own tick, light, date and time.

This is a draft on top of #1091. The shadows are drawn by the processor's painter for now; the graphics card's painter comes as further commits here, and the PR is marked ready after that.

![The sample house in a yard, the sun on 21 June at 16:00: its shadow and a garden wall's on the ground](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-shadows/2-sun-shadows-16h.png)

![The same view on 21 December at 13:00: long shadows](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-shadows/4-sun-shadows-december.png)

![Hidden Line: one tone for what is in shadow and what is turned from the light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-shadows/5-hidden-line-shadows.png)

## How it works

- `view3d/shadow.rs`: the scene's opaque triangles are drawn once from the light, depths only, with the rasterizer the picture already uses. A pixel of the picture is in shadow where its point lies behind that depth.
- The point is where the pixel's ray meets its triangle's plane, worked out in `f64`, not the picture's `f32` depth, so it is exact far from the camera. It is tested a little out along the face's normal (more the more edge on to the light the face is), which keeps a lit face from shading itself without letting light in under an eave (a test holds a wall dark up to the soffit under a sun at 70 degrees). The nine texels round it are weighed by where the point lies, so a shadow's edge is smooth up close.
- In shadow a face shows what a face edge on to the light shows (62%), so a shadow is never darker than a shaded wall. Hidden Line shows one tone, 80% of the paper, for a face in shadow and a face turned from the light. Wireframe shows none.
- Glass casts none: what is half clear or clearer lets the light through; a wall a view makes 30% see-through still casts.
- The map is fitted to what casts that isn't ground, inside the view's section box (a building cut open by the box still casts inside), at 25 mm a texel; a large model's map stops at four million texels and its texels grow. Ground receives shadows. Scans neither cast nor take one.
- The viewer's light casts nothing, since it lights whatever is seen. Ticking Cast Shadows under it stands the light still where it was and says so, one click. With the sun down, or no place set, the dialog and the command's reply (`shadows_cast`, `shadows_why_not`) say why nothing is cast.
- `graphic_display_options` takes `cast_shadows`; a file says it only when on, and no format number changes.
- A section's and an elevation's pictures cast none.

## Speed

The map depends on the scene, the light and what the view shows, never on the camera or the picture's size. The scene keeps it, so turning the view makes none (a test renders five cameras and counts one map), a change of visual style or display option keeps it, and the window and a sheet share it. An edit makes one with the new scene, and a section box being dragged keeps the map it had until the drag ends.

A command that makes a picture makes its scene too, as on main, so each picture of a shadowed view through `render` or `export` pays for its map: on the tower 2.2 s a picture against 0.86 s without.

Measured on the 20 storey sample tower (9,522 elements), pictures of 1600 x 1000 on four cores:

- Six turns of the view: 2.0 s without shadows, 2.4 s with them. No map is made while turning; asking for the kept map takes 0.01 ms.
- The map itself: 0.8 to 1.0 s, once, and again after an edit (1,658 x 2,551 texels of 37 mm; a house with a yard gets 1,365 x 934 texels of 25 mm in a fraction of that).
- Before a map is drawn the machine must have room for it (50 MB at the most while drawing, 17 MB kept); with none to spare the view is drawn without shadows.

## Tests

- New, all passing: `view3d_shadow_tests.rs` (14, engine: a wall's shadow falls away from the light and nowhere else and leaves 62%; it stays put from five cameras with one map made; style and display changes keep the map, hiding what casts makes another; the viewer's light casts nothing and the reply says why, also for the sun down; a lit face never shades itself, on a floor, a slope under low lights and a grazed wall; a wall is dark up to the soffit under an overhang; half clear casts none; Hidden Line's tone; the map's size for a house, a town and a long strip; a section box and its caps; a building cut open by a box that holds none of its corners; a dragged box keeps the map; an edge is smooth up close; file and undo). Two in the window's `tests/display.rs`: the tick under the viewer's light, and who draws a shadowed view.
- Three payloads added to the hostile sweep.
- Engine: 4,899 passed, 1 failed at the first commit (an older test that reads the command's reply word for word; the reply now says `cast_shadows` only when on, and that test passes). The engine's suite is being run again on the tip.
- The hostile sweep passed (run at the first commit; the changes after it are in the fit and the sampling, not in command code).
- Window: 3,115 passed, 2 failed in a box with no card and under load: `the_card_draws_a_section_box_s_caps_as_the_processor_does…` (a software graphics driver; fails there on main's code too) and a status bar link test that passes when run alone.
- `cargo fmt --check`, clippy on 1.100 with `-D warnings`, `cargo i18n check`: clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6W3rqx5xsSjRepKmN
