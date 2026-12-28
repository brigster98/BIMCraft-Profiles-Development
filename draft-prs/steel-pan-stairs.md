<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Commercial stairs are usually steel: thin bent sheets shaped like shallow trays, filled with concrete, between two steel channels. BIMCraft can't draw that stair, and what goes with it on the drawings is done by hand: the number of each stair, the strip on its steps, and dimensions like "12 risers at 6 7/8 in = 6 ft 10 1/2 in".

This adds the steel pan stair as a stair type, ready to pick in a new project, and three tools for any stair: numbers with a stair schedule, contrast strips on the steps, and dimensions that count the steps themselves.

The payoff is a commercial stair that can be drawn, listed and dimensioned without typing, and stays right when a floor height changes. It also mends something on every stair with stringers round its landings: today one of them runs across the landing where the flights meet it, and now it doesn't.

![A steel pan stair with channel stringers that carry on round its landing](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/steel-pan-stairs/steel-pan-from-above.png)

The full CI passed on every Linux and Windows job at 94b0c1d0, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52238842724). It doesn't show green because its macOS jobs never got a machine.

## Steel pan stairs

- `pan` on a stair type: the thickness of the sheet its treads and landings are made of. `tread_thickness` is then the pan and its fill together, `fill_material` is what fills it, and the riser is a plate that leans out by the `nosing`. With `riser_thickness` 0 the pan keeps an upturned front edge. Pans stand between closed stringers.
- `stringer_web` and `stringer_flange`: closed side stringers become channels with their toes turned out, inside `stringer_width` by `stringer_depth`, the depth square to the slope.
- Winders, curved and spiral stairs, and landings are pans too.
- Pans and fill stop at the inner faces of the stringers everywhere, winders and part-width flights included, and the stringers reach as far as the first riser leans.
- In Type Properties it is a Construction of its own, Steel Pan on Stringers, which shows the rows a pan has and leaves out those it doesn't.
- In IFC the fill is a covering of its own, with its own material.
- Landing stringers, for every stair type that has them: they no longer run across the foot or the head of a flight, where they stood 50 mm over the landing in the way, and they meet in mitres at the corners.

![Stringers round a landing: main on the left, this branch on the right](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/steel-pan-stairs/landing-stringers-main-and-branch.png)

The meshes are kept with the other shaped treads, so turning the camera makes none again (tested).

## Stair numbers and a stair schedule

![The Stair Schedule: a line for each storey of two stairs, one of them three storeys tall](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/steel-pan-stairs/stair-schedule.png)

- `stair_numbers` numbers stairs from the lowest up, and across a floor from the top of the plan down and left to right. A stair that has a number keeps it, the newer of two alike gets the next, and `again` starts over from 1. `prefix` sets what stands before the number.
- The number is the stair's Mark, so tags and schedules read it already.
- Once a project's stairs are numbered, a new stair gets the next number as it is placed, and so does a copy, an array's stair or one in a second instance of a group.
- Stair Schedule is in New Schedule's ready-made list. Its category has a row for each storey of each stair, and picking a row picks the stair.
- Every schedule now sorts the numbers in a mark or a type's name by value: Stair 2 before Stair 10; D-2, D-2b, D-3, D-10; Fixed 600 x 900 before Fixed 1200 x 1500. Schedules people already have may list some rows in this new order.
- Number Stairs is in the Circulation panel's list and in the Tools palette.

## Contrast strips

![Yellow strips on every step of a steel pan stair](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/steel-pan-stairs/strips-3d.png)

- `strip_width`, `strip_setback`, `strip_material` and `strip_ends` on a stair type. A width of 0 is no strip, which is what every stair type has today.
- It goes on straight flights, winders, spirals and landings, and stops at closed stringers.
- Plans draw its two lines. 3D gives it its material. IFC writes it as a covering of the stair with that material.
- The strips are kept with the other parts of a stair, so turning the camera makes none again.
- Type Properties has a Contrast Strip group: the width, and once there is one, the setback, the material and a tick box for the first and last step only.

## Dimensions that count the steps

![Three storeys at 1/8 in to the foot, each count level beside its flight](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/steel-pan-stairs/dimensions-three-storeys.png)

- A stair's flights can be dimensioned by name: foot, head, first and last riser, and the clear sides between closed stringers. The names hold when risers are added or taken away. Sections and elevations can measure them too.
- The headroom is measured where it is least, and the dimension follows that place.
- `steps` on a dimension reads the count and the size of each step as well as the length. Where the steps aren't all one size it reads the length alone.
- `stair_dimensions` places them all in a plan, a section or an elevation. Asked twice, it places nothing twice. A plan gets the flights of the stair's own storey, whatever levels are drawn between. A section or an elevation gets only the flights it shows.
- Dimension Stair is on the ribbon and in the right-click menu when one stair is selected, in a plan, a section or an elevation. A dimension's Properties have a Show Steps tick box where there are steps to count.
- A riser size rounded to a sixteenth, so that the count times it isn't the total shown, is marked ±.
- A count too long for its flight breaks onto two lines, then three. The three lines stand level beside a riser count, so it stays by its flight at 1:100.

## File format

46: an older build can't read a stair schedule, or a dimension on a stair in a section, and now says why. The pan's and the strips' values it leaves out, and draws solid treads and plain stringers of the same sizes.

## Not done

- Framed landings (a header channel under the landing's front edge) and grating treads.
- A stringer named from the steel catalogue, so it has a real size and its steel is weighed. Today the steel of a stair is weighed nowhere.
- The turn of a stair with winders isn't dimensioned in plan, and in a section its rise reads as a length alone.
- A stair can't lose a flight that a dimension measures: the message names the view, and the dimension is deleted there first.

## Worth knowing

- The stair type dialog says a plain stringer's depth is measured square to the slope, while the code measures it straight down. A channel here is measured square to the slope, as steel is. The plain stringer is left as it is.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6QoLgfT9QF9R4Sa23
