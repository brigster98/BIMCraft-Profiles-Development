<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today a fascia, a gutter or a downspout can only be placed in the 3D view. In an elevation, where a roof's eave is plainest to see, the buttons turn on but nothing lights, and a click answers with an error that names the wrong kind of view.

With this change these tools work in sections and elevations just as they do in 3D: point at the eave, it lights along its whole length, click, and it's there. A placed sweep, fascia or gutter can also be picked, edited and deleted there.

It also puts where every tool works in one place, so the status bar, a click and the tool kept in hand when another view is opened always agree, and the next tool to need this gets it without being wired into each view by hand.

![Fascia in an elevation: the eave under the pointer lights along its whole length](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/fascia-in-elevations/fascia-lit-rev-light.png)

![A placed gutter picked in an elevation, dark theme](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/fascia-in-elevations/gutter-picked-bimcraft-dark.png)

## What changes

- **One entry for the tools that pick by a view's camera** (`orbit/by_camera.rs`). The 3D view and sections and elevations hand it what is under the pointer and how they see, and it does the hover, the paint and the click. Wall: Sweep and Wall: Reveal went through two paths, one per view, and now share this one, behaving as before.
- **In sections and elevations now**: Fascia, Gutter, Downspout, Add/Remove Segments, Add/Remove Walls and Modify Returns. Modify picks a placed sweep, fascia or gutter, lit alone, and Tab goes on to its wall or roof.
- **Only what the view shows is offered** (`view3d::Sight`): inside its crop and depth, not behind its line, not on a hidden roof. Of two eaves on one line the nearer is taken. An eave that looks away, or is seen end on, isn't offered, and a click on it says to use a view it faces.
- **One table of where each tool works** (`tool_views.rs`), with no catch-all: a new tool doesn't build until it says. Prompts and clicks read it. Opening another view keeps the tool in hand when it works there; otherwise Modify takes over and the status bar says why. Before, opening an elevation dropped Fascia, Gutter and Wall: Sweep without a word, and Copy, Array, Scale and Detail View said they only work in plans while working in elevations.
- **A small change in 3D**: these tools no longer offer a roof the view hides.

No change to the file format.

## Not in this PR

- An eave hidden behind another roof or a wall is still offered, as it is in 3D.
- Dragging a sweep's end grips stays in the 3D view.
- Doors, windows, components, Attach, Join Roofs and Paint in elevations come later, on the same entry.

## Tests

- Clicks in the elevations of a made-up house for each tool, the lit edge and the result checked, with an eave end on, eaves behind the viewer and turned away from inside a section, and two wings where the nearer eave wins. The same roof drawn clockwise and a courtyard's own eaves give the same answers.
- Every tool tried in every kind of view: its prompt and its click say what the table says.

The full CI passed on every Linux and Windows job at b236b570, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52292244034). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6w9DxPsLTt2CKzqLr
