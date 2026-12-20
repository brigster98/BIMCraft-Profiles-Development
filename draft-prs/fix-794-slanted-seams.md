<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A slanted wall (one that leans out of plumb) is built in the 3D view as several pieces: one either side of each door or window, one under it and one over it. On a curved slanted wall those pieces were already joined into one smooth surface. On a straight one each piece kept a face of its own, so the 3D view drew a line wherever two pieces met: straight down from each opening's corners to the wall's foot, and up to its top.

This PR numbers a straight slanted wall's pieces by the plane they lie in, the same way an upright wall's pieces already are. Each face of the wall is one face again, and the stray lines are gone. Nothing changes for upright or curved walls.

Fixes #794. Thanks to @PHSantos98 for the report.

## The cause

`walls::slant::pieces` lofts a slanted wall in closed pieces, cut along it at each jamb and up it at each sill and head. `view3d::wall_solids` gives each piece to `shared_faces`, which joins a curved wall's pieces into one `shared` round surface, but returned a straight wall's pieces unchanged: `Solid::Mesh` with `shared: false`. `facets` then gave each piece's flat faces a number of their own, and the 3D view draws an edge between pixels of different faces. An upright wall's prisms carry no face number, and a straight wall cut by a family's void is already made `shared` in `cut_by_voids` "so those splits draw no lines".

## What it changes

- `view3d::shared_faces`: a straight wall's lofted pieces come back `shared`, so their flat faces are numbered by plane (`PlaneTable`), as an upright wall's prisms are. One line plus its doc comment.

## Before and after

A wall 10° out of plumb with a window, in the 3D view (left: before; right: after):

![A slanted wall with an opening, before (left) and after (right)](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/3b065129df52211888a113e81c2a7d1c952ef9c9/issue-794/slanted-wall-before-after.png)

## Tests

`view3d::tests::a_straight_slanted_walls_faces_are_one_plane_each_round_its_openings`, written first and seen failing (four exterior planes, one per piece): a wall leaning 10° with a window, and one leaning -20° with a window and a door; its exterior face, its interior face and its top are one plane each in the scene.

`cargo test -p bimcraft-core` with this and the #915 fix together: 4,808 passed, 16 ignored, 0 failed. The desktop's 2,965 tests passed, apart from 7 egui_kittest tests that need a graphics adapter this build machine lacks. `cargo i18n check` passes after `cargo i18n update` (source lines moved). `cargo fmt --check` passes. `cargo clippy --workspace --all-targets -- -D warnings` passes on Rust 1.100.

A side note for maintainers: `crates/core/src/wall_shape_tests.rs` (slanted, curved slanted and profiled walls) isn't declared as a module in `lib.rs`, so none of its tests are compiled or run. I left it alone here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF87iFKdXnaJggTkh2m
