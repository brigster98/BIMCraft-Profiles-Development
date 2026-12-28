<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1217.** The diff here includes its commits until it merges.

## In short

A stair in a public building usually has a guard on its open side and a handrail along its wall, and the handrails have to run on past the first and last steps so a hand finds them early. Today both sides get the same railing, and the extensions are worked out and typed in by hand.

One click now gives each side the railing it needs, and a wide stair a handrail up its middle. Handrails run on as the project's building code asks and turn back into the wall, the guard or the floor, so none ends in the air.

## Pictures

![The foot of the stair, its handrail running on and turning back to the guard](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-extension.png)

Past the foot, the handrail runs on at the slope and turns back to the guard.

![The handrail round the narrow gap between two flights at a landing](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-tight-well.png)

Round a gap of 6 in between two flights, in one piece.

## What changes

- `railing` takes a type for a side along a wall (`wall_type`) and one for the middle of a wide stair (`middle_type`), beside the usual `type`. The Railing tool has both on its Options Bar.
- A handrail in the middle goes up each flight and stops at the landings, as many as the code's reach asks for. It moves as the stair is made wider.
- A handrail runs on past its stair (`run_on`): level at the top, at the stair's slope at the foot, then into its wall, back to the guard's last post, or down to the floor.
- The numbers come from a new Handrails section of the building code data, each with its source and marked unchecked. They are copied into the railing type, where a project changes them.
- The inside handrail goes round a tight well in one piece, at its own height.
- File format 53. An older build would end a handrail at the last riser and lose one up the middle, so it says the file is newer. Older files open unchanged.
- Drawing a railing never reads the building code, and a railing is still only made again when it, its type or a host changes.

## Checked

- New tests: the open side and the wall side of one stair, a 2 m wide stair, both ends of a handrail against the code's numbers, each way of ending, and wells of 0, 150 and 300 mm.
-
- The full CI passed on every Linux and Windows job at 6f59f66b, #1221's last commit, which holds all of this one, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52238365431). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
