<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today, when you make a floor with Pick Walls, BIMCraft already lets you choose the wall's finish face or its core face (Extend into wall (to core)), add an Offset, and flip to the other side. But once you press Finish, the floor forgets which wall each edge came from. Move the wall, or give it thicker siding, and the floor stays where it was.

This PR makes a picked floor edge remember its wall, the face it was picked on, and its offset, and follow that wall after Finish. If the wall moves, turns, flips or gets another type, the edge goes back onto the same face, worked out again from the wall's current layers. The edges it meets stretch to meet it, all in the same undo step. That's how Revit's Pick Walls floor behaves.

The payoff: a floor drawn to the face of stud stays on the stud however the walls change. That's how framed buildings are laid out. Agents get the same thing as a command, by naming the walls.

Draft. Closes #680. Stacked on #955 (dimensions to the core face), which it builds on and which should merge first.

## What it adds

- **`SketchLine.picked`**: `{wall: GUID, face, offset?}` (`pick_walls::Picked`). `face` is `exterior-finish`, `interior-finish`, `exterior-core`, `interior-core` or `centre`, as `floor`'s `outline` names them. The wall is held by GUID and listed in `visit_refs!`, so the lookup finds a wall's floors and Insert from File remaps it.
- **Following** (`pick_walls::follow`, after each command, in its undo step): a floor whose picked walls the command changed is fitted again (`pick_walls::fit`). That means a wall element that differs, or a type that differs, including an Edit Type of its layers. Each picked line goes on its face line, and at each corner it meets the line it joined there. A drawn line that meets it runs on along itself. The outline is then solved again (`shape_within` keeps the top's shape). Candidates come from what points at the changed walls (`referrers`). Only a change of settings or types walks the floors.
  - A **flipped** wall keeps the floor on the same side: the pick takes the face of the same kind on the other side. A Revit 2027 check showed this. After a flip, a Pick Walls floor edge stays on the core face on the same side, and moves only as far as that face moved.
  - A **type change** keeps the edge on the face it names, worked out from the new layers. Also checked in Revit 2027: an asymmetric type moves the edge to the new core face.
  - A floor **pasted** without the walls it was picked on lets them go, its edges kept as drawn lines; pasted with them, it follows the copies.
  - Walls that a **locked or equal dimension** moves are followed too: following runs after `constraints::keep`.
  - A floor **moved or redrawn** by the command keeps the picks that still lie on their faces, so one moved with its walls keeps them. It lets the others go, as a line changed by hand in Revit is no longer tied to its wall.
  - A **deleted wall** leaves its line where it was, drawn, and the reply's `warning` says so.
  - A change that would leave the floor **no outline** is refused, naming the floor, because the model is validated in one place.
- **Commands**: a `floor` or `edit_boundary` sketch line takes `picked: {wall: id | GUID, face, offset?}`. A line given by `picked` alone is that face's line, joined at its corners (`pick_walls::join_corners`, moved here from the desktop). So `floor {sketch: [{picked: {wall: 100001, face: "exterior-core"}}, …]}` is Pick Walls for agents. A wall that isn't one, an unknown face, or an offset past ±`MAX_COORD` is refused. `Model::check` refuses `picked` on any sketch but a floor's.
- **Desktop**: Finish sends the floor's picked lines with their walls. Edit Boundary opens with them picked again, so the Options Bar's Extend into wall (to core), Offset and Flip apply to them. A picked line run on or cut back along its face (a corner join, a trim, a grip slid along it) stays picked, where before any change dropped it. Off the face, it's drawn. The Pick Walls Options Bar is unchanged.
- File format 22, with no bump, since 22 hasn't been released. There's a "22 also:" note: an earlier build of 22 leaves `picked` out, and its floor stays where it is.
- Docs: `docs/areas/levels-walls-roofs.md` (floors, Pick Walls) and the `floor` command's params doc.
- Not in this PR: ceilings', roofs' and shafts' Pick Walls lines, which Revit also ties to walls. `picked` sits on the shared sketch line so they can follow later. The soffit's own locks could also move onto it.

## How Revit does it (clean-room, from Autodesk's public help and a Revit user's checks)

- [Create a Floor](https://help.autodesk.com/cloudhelp/2025/ENU/Revit-ArchDesign/files/GUID-A688CED0-E08C-4ED3-A8E8-14CBE78902BB.htm): Pick Walls, Offset, and Extend into wall (to core), which measures the offset from the wall's core.
- [Autodesk Community: why doesn't the floor move when I move these walls?](https://forums.autodesk.com/t5/revit-architecture-forum/why-doesn-t-the-floor-move-when-i-move-these-walls/m-p/13019215) and [constraining a floor edge](https://forums.autodesk.com/t5/revit-architecture-forum/global-parameters-removes-the-ability-to-constrain-floor-edge/m-p/12795066): users rely on Pick Walls so that a floor follows its walls.
- Revit 2027, checked by a Revit user: a Pick Walls floor edge follows a type change to the new core face, and after a flip it stays on the same side, on that side's core face.

## Pictures

![Pick Walls on a floor's boundary](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/floors/pick-walls-extend-into-wall.png)

Edit Boundary with Pick Walls and Extend into wall (to core). The picked lines follow their walls afterwards.

## Tests

- Core (`pick_walls_tests`): picked on core and finish faces with an offset, kept in the file and in `elements`; following a moved wall, with one undo putting both back; staying on the core face through a type change and an Edit Type; a drawn line stretching to a picked one, with a drawn edge not following; a floor moved off its walls letting go, one moved with them keeping them, a deleted wall leaving its edge; Edit Boundary keeping the picks it's given, picks by GUID, and the refusals.
- The hostile sweep has new payloads for `picked`.
- Desktop: `a_floor_picked_on_the_walls_follows_them_and_edit_boundary_picks_its_lines_again`. The existing Pick Walls tests still pass.
- `cargo test -p bimcraft-core`: 4,497 passed, 0 failed, 16 ignored.
- `cargo test -p bimcraft-ui-egui`: 2,968 passed. 7 fail only because the test machine has no graphics adapter ("No adapter found"); they fail the same way on main there. The sketch tests, including the new one, pass 42/42.
- `cargo fmt --check`, `cargo +1.100 clippy --workspace --all-targets -- -D warnings` and `cargo i18n check` are clean.
- Branch tip: 35d034d2 (merges #955 at 4a0305f0, on upstream main 7e7ccf1f), stacked on #955.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7chymj6hWwrgiMgbg
