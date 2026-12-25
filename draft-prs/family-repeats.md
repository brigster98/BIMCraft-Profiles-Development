<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
**Depends on #939** (groups and arrays of symbols in a family), so its commits show here until it merges. It also carries #1122's one commit, so the checks can run.

## In short

In a family, an array can repeat 2D symbols but nothing solid. A window's muntins, a shutter's louvers, a cornice's dentils or a bookcase's shelves have to be drawn one by one, and a wider type doesn't get more of them.

This lets the same Array tool repeat 3D parts: forms, voids and nested families. How many there are can be a number, a parameter, or a spacing, and how far they reach can be a parameter too, so each type works out its own.

The payoff: draw one muntin, say "evenly between the two stiles", and every size of the window has the right ones.

![One bar arrayed between two ends, its spacing setting how many](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-repeats/front-light.png)
![The same in 3D: the bar drawn is faint, since none stands at the end](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-repeats/3d-light.png)

## What it does

- **Array** on forms or nested families takes its two points in a plan or an elevation, on that view's work plane: linear, radial or in rows and columns.
- **Between** is a new method: the parts divide the distance evenly and neither end is taken. The part you drew stays visible, faint, so it can be edited.
- **Count By** in Properties is a number (or a parameter), a maximum spacing or a minimum spacing, center to center. The spacing is kept as a setting of its own (`spacing`), so it holds when the reach or the method changes, from the window or from a command. **Reach** is a length or a formula such as `Width`.
- The count may be 0, so one type can have no bars.
- An arrayed void cuts at every place, a door's or a window's wall included.
- Clicking any copy, in any view, selects the group.
- Shared nested families are elements of their own at each place, and keep their GUIDs when the count changes.
- Each part is built once and moved to its places. Turning the camera builds nothing.

Limits: 2,000 copies of parts and 100,000 cuts in a family.

Also here: renaming a parameter now renames it in an array's count and reach (this mends #939's symbol arrays too), and `roundup` and `rounddown` take a number within a billionth of a whole one as that whole one, as `=` already does. In millimetres, 48" over 16" came to 3.0000000000000004, which rounded up to 4.

## Not in it yet

Symbols and 3D parts in one group, an array along a path, and leaving the copies behind when an array of 3D parts is taken apart: its button is named Remove Array, and the part you drew stays.

## Tests

- The engine's full suite: 4,951 pass. Its 43 separate test files pass.
- The desktop's full suite: 3,182 pass. One graphics card test (`the_card_draws_a_section_box_s_caps…`) fails on the software renderer it ran on, and does the same on main.
- The sweep of hostile values over every command passes, and a new test gives them to every field of an array of 3D parts.
- Clippy 1.101 finds nothing.
- A made-up house of 100 windows with 60 shared bars each takes as long to place and edit with the bars arrayed as with them placed one by one.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6SLMeiZ7sVmSpukCu
