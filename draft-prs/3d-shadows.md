<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Draft. Depends on #1091 (the 3D view's light).** The diff here includes its commits until it merges. The graphics card's half is in, and the suites have run on it.

## In short

A 3D view can be lit by a fixed light or the sun (#1091), but nothing casts a shadow: a roof's overhang, a porch or the house next door leave no mark on the wall or the ground, so a sun study can't be read.

With this PR, Graphic Display Options has a Cast Shadows tick. What stands between the view's light and a face darkens it, in Shaded and in Hidden Line, in the window, in a picture and on a sheet. Each view keeps its own tick, light, date and time.

This is a draft on top of #1091. The processor's painter and the graphics card's draw the same shadows from one kept map, so turning the view costs nothing extra and an edit redraws only the part of the map it touched.

![The sample house in a yard, the sun on 21 June at 16:00: its shadow and a garden wall's on the ground](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-shadows/2-sun-shadows-16h.png?v=2)

![The same view on 21 December at 15:00: long shadows](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-shadows/4-sun-shadows-december.png?v=2)

![Hidden Line: one tone for what is in shadow and what is turned from the light](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/3d-shadows/5-hidden-line-shadows.png?v=2)

## How it works

- `view3d/shadow.rs`: the scene's opaque triangles are drawn once from the light, depths only, with the rasterizer the picture already uses. A pixel of the picture is in shadow where its point lies behind that depth.
- The point is where the pixel's ray meets its triangle's plane, worked out in `f64`, not the picture's `f32` depth, so it is exact far from the camera. It is tested a little out along the face's normal (more the more edge on to the light the face is), which keeps a lit face from shading itself without letting light in under an eave (a test holds a wall dark up to the soffit under a sun at 70 degrees). The nine texels round it are weighed by where the point lies, so a shadow's edge is smooth up close.
- In shadow a face shows what a face turned straight from the light shows (52%), so a shadow is as dark as the darkest wall and never darker. Hidden Line shows one tone, 80% of the paper, for a face in shadow and a face turned from the light. Wireframe shows none.
- Glass casts none: what is half clear or clearer lets the light through; a wall a view makes 30% see-through still casts.
- The map is fitted to what casts that isn't ground, inside the view's section box (a building cut open by the box still casts inside), at 25 mm a texel; a large model's map stops at four million texels and its texels grow. Ground receives shadows. Scans neither cast nor take one.
- The viewer's light casts nothing, since it lights whatever is seen. Ticking Cast Shadows under it stands the light still where it was and says so, one click. With the sun down, or no place set, the dialog and the command's reply (`shadows_cast`, `shadows_why_not`) say why nothing is cast.
- `graphic_display_options` takes `cast_shadows`; a file says it only when on, and no format number changes.
- A section's and an elevation's pictures cast none.
- The graphics card casts the same shadows from the same map. It holds the map's depths in a buffer (4 bytes a texel, 17 MB at the most, sent once a map) and the opaque surfaces' shader looks them up the way `ShadowMap::lit` does, with the same three constants handed over as uniforms. It draws no pass of its own from the light: the card holds only what the camera sees of a big mesh, and a map drawn from part of it would lose the shadows of what is out of sight. One rule says what casts, for both painters.
- The worker that makes a scene and its mesh makes the map with them, so the interface's thread only hands over what is kept. Ticking Cast Shadows or changing the light keeps the mesh on the card.
- An edit drawn as a patch over the mesh has a map of its own: the scene's map, drawn again only in the rectangle round the elements that cast otherwise than before (`Scene::shadow_map_over`). The whole map is made only when the edit reaches past it or over half of it. After a change of light the scene's own map is made and kept first, so each edit after it draws a part too, and an edit that changes no shadow (a pane of glass) hands back the scene's own map, so the card is sent nothing.
- Found on the way, in #1091's code: a light handed to the card with the mesh and camera it had already drawn left the surfaces lit by the light before until the camera moved. The picture is now made again, with a test.

## Speed

The map depends on the scene, the light and what the view shows, never on the camera or the picture's size. The scene keeps it, so turning the view makes none and sends none to the card (tests count one map for five cameras, and one upload for four), a change of visual style or display option keeps it, and the window and a sheet share it. A section box being dragged keeps the map it had until the drag ends. Two views with a light each keep a map each on the card.

Measured on the 20 storey sample tower (9,522 elements), pictures of 1600 x 1000 on four cores. The box has no graphics card, so the card's numbers are a software driver's and only compare with each other:

- Six turns of the view on the card: 1.30 s without shadows, 1.42 s with them. Nothing is made or sent while turning.
- Six turns in the processor's picture: 2.0 s without, 2.4 s with.
- The map made whole: 0.8 s, once (1,658 x 2,551 texels of 37 mm; a house with a yard gets 1,365 x 934 texels of 25 mm in a fraction of that).
- One edit (a wall moved): the patch 9 ms, its map 67 ms, drawing 151,392 of 4.2 million texels again.
- A command that makes a picture makes its scene too, as on main, so each picture of a shadowed view through `render` or `export` pays for its map: on the tower 2.2 s a picture against 0.86 s without.
- Before a map is drawn the machine must have room for it (50 MB at the most while drawing, 17 MB kept); with none to spare the view is drawn without shadows.

Left for later: a machine without a graphics card still pays for the whole map after each edit, since the processor's own picture makes it whole; when an edit on the card does need the whole map (it reaches past the map or over half of it), the edit's picture waits for it, under a second on the tower; the card is sent the whole map after an edit, not the rectangle.

## Tests

- Engine, `view3d_shadow_tests.rs` (16): a wall's shadow falls away from the light and nowhere else and leaves 52%; it stays put from five cameras with one map made; style and display changes keep the map, hiding what casts makes another; the viewer's light casts nothing and the reply says why, also for the sun down; a lit face never shades itself, on a floor, a slope under low lights and a grazed wall; a wall is dark up to the soffit under an overhang; half clear casts none; Hidden Line's tone; the map's size for a house, a town and a long strip; a section box and its caps; a building cut open by a box that holds none of its corners; a dragged box keeps the map; an edge is smooth up close; file and undo; a map says where it lies; an edit's patch has a map equal to one made from scratch with under half its texels drawn, whole when the edit leaves it, the scene's own for a change of light or an edit that casts as before, and a part again for each edit after a new light.
- Card, `gpu.rs`: the card's picture against the processor's with shadows cast, Shaded and Hidden Line, from three sides, in perspective, and of a building cut open seen from outside and from a room inside; a map is sent once for four cameras, two views' maps stay, none handed over casts none; another light draws the surfaces again.
- Window, `tests/display.rs`: the tick under the viewer's light; a shadowed view stays on the card with the mesh it had, a turn keeps the map, another light brings another.
- Three payloads in the hostile sweep.
- At 7cf849ea (the processor's half): engine 4,903 passed, none failed; separate test files 322; the hostile sweep passed at the first commit; window 3,115 passed, 2 failed in a box with no card and under load (`the_card_draws_a_section_box_s_caps_as_the_processor_does…` on a software driver, as on main's code, and a status bar link test that passes alone).
- At fcbe61dc (with the card's half): engine 4,905 passed, none failed; separate test files 322, none failed; window 3,119 passed, 1 failed, the caps test above on the box's software driver. The hostile sweep is not run again: no command's code changed since it passed.
- `cargo fmt --check`, clippy on 1.100 with `-D warnings` and `cargo i18n check`: clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6W3rqx5xsSjRepKmN
