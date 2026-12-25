<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
**Depends on #939** (groups and arrays of symbols in a family), so its commits show here until it merges.

## In short

In a family, an array can repeat 2D symbols but nothing solid. A window's muntins, a shutter's louvers, a cornice's dentils or a bookcase's shelves have to be drawn one by one, and a wider type doesn't get more of them.

This lets the same Array tool repeat 3D parts: forms, voids and nested families. How many there are can be a number, a parameter, or a spacing, and how far they reach can be a parameter too, so each type works out its own.

The payoff: draw one muntin, say "evenly between the two stiles", and every size of the window has the right ones.

![One bar arrayed between two ends, its spacing setting how many](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-repeats/front-light.png)
![The same in 3D: the bar drawn is faint, since none stands at the end](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-repeats/3d-light.png)

## What it does

- **Array** on forms or nested families takes its two points in a plan or an elevation, on that view's work plane: linear, radial or in rows and columns.
- **Between** is a new method: the parts divide the distance evenly and neither end is taken. The part you drew stays visible, faint, so it can be edited.
- **Count By** in Properties is a number (or a parameter), a maximum spacing or a minimum spacing, center to center. **Reach** is a length or a formula such as `Width`.
- The count may be 0, so one type can have no bars.
- An arrayed void cuts at every place, a door's or a window's wall included.
- Clicking any copy, in any view, selects the group.
- Shared nested families are elements of their own at each place, and keep their GUIDs when the count changes.
- Each part is built once and moved to its places. Turning the camera builds nothing.

Limits: 2,000 copies of parts and 100,000 cuts in a family.

Also here: renaming a parameter now renames it in an array's count and reach, and `roundup` and `rounddown` take a number within a billionth of a whole one as that whole one, as `=` already does. In millimetres, 48" over 16" came to 3.0000000000000004, which rounded up to 4.

## Not in it yet

Being changed next on this draft: a spacing kept as a setting of its own instead of inside the count's formula, so scripts keep it true too.

Symbols and 3D parts in one group, an array along a path, and Ungroup leaving the copies behind for 3D parts (it leaves the one drawn).

## Tests

The 607 family tests of the engine and the array's own tests in the desktop pass, and Clippy finds nothing in the lines added. The full suites are still running, so this is a draft.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6SLMeiZ7sVmSpukCu
