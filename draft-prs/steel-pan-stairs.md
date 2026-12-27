<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Commercial stairs are usually steel: thin bent sheets shaped like shallow trays, filled with concrete, between two steel channels. BIMCraft can draw concrete stairs and stairs with solid treads, but not this one.

This adds it as a stair type. A new project has "Steel Pan - Channel Stringers" ready to pick, and it draws right with nothing to set: trays, fill, leaning risers, and channels that carry on round the landing.

The payoff is that sections, 3D views and IFC files show the sheet and the concrete as the two materials they are. It also mends something on every stair with stringers round its landings: today one of them runs across the landing where the flights meet it, and now it doesn't.

![A steel pan stair with channel stringers that carry on round its landing](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/steel-pan-stairs/steel-pan-from-above.png)

![The same stair in plan](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/steel-pan-stairs/steel-pan-plan.png)

**This is a draft.** The stair, code, type dialog and language tests pass. Still to come on this branch: the full test suites.

## What changes

- `pan` on a stair type: the thickness of the sheet its treads and landings are made of. `tread_thickness` is then the pan and its fill together, `fill_material` is what fills it, and the riser is a plate that leans out by the `nosing`. With `riser_thickness` 0 the pan keeps an upturned front edge. Pans stand between closed stringers.
- `stringer_web` and `stringer_flange`: closed side stringers become channels with their toes turned out, inside `stringer_width` by `stringer_depth`, the depth square to the slope.
- Winders, curved and spiral stairs, and landings are pans too.
- Pans and fill stop at the inner faces of the stringers everywhere, winders and part-width flights included, and the stringers reach as far as the first riser leans.
- In Type Properties it is a Construction of its own, Steel Pan on Stringers, which shows the rows a pan has and leaves out those it doesn't.
- In IFC the fill is a covering of its own, with its own material.
- Landing stringers, for every stair type that has them: they no longer run across the foot or the head of a flight, where they stood 50 mm over the landing in the way, and they meet in mitres at the corners.

![Stringers round a landing: main on the left, this branch on the right](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/steel-pan-stairs/landing-stringers-main-and-branch.png)

The meshes are kept with the other shaped treads, so turning the camera makes none again (tested).

No file format change: an older build leaves the four new values out and draws solid treads and plain stringers of the same sizes.

## Not done

- Framed landings (a header channel under the landing's front edge) and grating treads.
- A stringer named from the steel catalogue, so it has a real size and its steel is weighed. Today the steel of a stair is weighed nowhere.

## Worth knowing

- The stair type dialog says a plain stringer's depth is measured square to the slope, while the code measures it straight down. A channel here is measured square to the slope, as steel is. The plain stringer is left as it is.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6QoLgfT9QF9R4Sa23
