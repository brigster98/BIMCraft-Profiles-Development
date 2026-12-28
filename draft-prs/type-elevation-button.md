<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Annotate > Text > Graphic Legend draws the front of one door or window type. It only works in a drafting view, but the button could be started anywhere, and then every click was refused.

The refusals didn't help either. In a plan it said to open a drafting view, which a new project doesn't have. In the 3D view and in sections it said the tool works in plans, which it doesn't.

Now the button is grey outside a drafting view, and hovering over it says what it draws and how to make a drafting view. It is also called Type Elevation, because it places one elevation and not a legend.

![Top, in a plan: the button is grey and its tip says how to make a drafting view. Bottom, in a drafting view: the button works.](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/type-elevation/new-button-ribbon.png)

Top: in a plan. Bottom: in a drafting view.

## What changes

- The button is grey in every view but a drafting view, on the ribbon and in the Tools palette. Edit Tools can still pick it.
- Its tip while grey: "Type Elevation draws the front of one door or window type in a drafting view. Make a drafting view with View > Create > Drafting View, or open one from the Project Browser." If the tool is left on while another view opens, a click there says the same in a plan, a section, the 3D view and a sheet.
- The new name shows on the button, the Modify tab, the category and the command's title. The command stays `graphic_legend` and files keep their keys, so scripts and saved projects are unaffected.
- The renamed texts show in English in the other languages until they are translated again.

It draws exactly what it drew before.

## Tests

- A new window test checks that the button is grey in a plan, that its tip says how to make a drafting view, and that a click in the 3D view and in a section no longer sends the user to a plan.
- On main cd72e63d, 179 nearby window tests pass (annotation, drafting views, ribbon, Find, languages), and format, Clippy on the window's crate and the translation check are clean. Before that merge, on main e81377e0, all 3,961 window tests passed.
- The core's only change is the command's title.
- Looked at on the ribbon, dark and light, and in the Tools palette, dark.

The full CI passed on every Linux and Windows job at bcebde81, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52287839695). It doesn't show green because its macOS jobs were cancelled, most for want of a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8VQxpoM2yUtcib4a9
