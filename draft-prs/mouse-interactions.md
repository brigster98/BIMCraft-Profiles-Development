<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #957** (roof soffits), which depends on #945 (roof gutters). Please take those first. The diff here includes their commits until they land.

## In short

Some placing tools still trip people up under the mouse. In Wall: Sweep, a click that misses every wall still adds a sweep to the last wall hovered. In Fascia and Gutter, a click on empty space puts up an error, when it should end the run. Pick Walls takes one wall per click. And there is no quick way to start the last tool again.

This PR makes those tools behave as users of BIM tools expect. A click on empty space finishes Wall: Sweep, Fascia and Gutter and goes back to Modify. The first Esc ends the run being placed and keeps the tool, and the second Esc leaves it. In Pick Walls, Tab lights the whole chain of joined walls and one click takes all of them. The right-click menu gains Repeat [last tool] and Recent Commands, and Enter in Modify repeats the last tool.

The payoff is fewer stray elements and fewer clicks. A roof footprint or a floor round a building becomes Tab and one click instead of one click per wall.

The fascia tool is in `main`.

## What it changes

- **A click on nothing finishes the tool** (`BimApp::finish_placing`). Place Wall Sweep, Place Fascia and Place Gutter place nothing on a miss and go back to Modify. The wall sweep's aim is dropped as soon as the pointer leaves every wall (`orbit/sweeps.rs`), so it never lands on the last wall hovered. Before, Fascia and Gutter showed an error box and only Restart ended a run.
- **Esc in two steps** (`BimApp::escape`). The first Esc ends the fascia or gutter being placed (`fascia_current`, `gutter_current`) or lets go of the wall sweep's held height (`sweep_lock`), and keeps the tool. The second leaves it.
- **Tab in Pick Walls** (`bimcraft_core::chain::wall_chain` and `end_to_end` in the core, `Sketch::pick_chain` and `canvas.rs` in the window). With Pick Walls in any sketch (roof footprint, floor, ceiling, soffit), Tab lights the walls joined end to end with the one under the pointer, at any angle, and the status bar reads "Chain of walls or lines: N walls". The chain stops where three or more walls meet and goes round once when the walls close a loop. A click puts a line on every wall in the chain, all on the side of the chain that was clicked (inside or outside), joined at the corners and locked as single picks are. A second Tab, Esc or moving off the walls goes back to one wall.
- **Repeat and Recent Commands** (`context.rs`, `BimApp::recent_tools`, `BimApp::place_title`). Every placing tool started (one with a "Place …" or "Create …" contextual tab) goes first in a list of the last five, each listed once. The view's right-click menu offers "Repeat [Place Wall]" and a "Recent Commands" submenu, newest first. Enter in Modify, with nothing selected, Tab-lit or typed, starts the last tool again. Neither is offered inside a sketch. Tools that work on one element (Modify Returns, or Excavate on its ground) are left out, as it may be gone by then. `context::menu` now takes a `Lists` struct (levels and recent names) in place of `Levels`.
- Docs: `docs/areas/desktop.md` (Tab chains in Pick Walls, and a new "Finishing and repeating tools" section). New interface strings go through `cargo i18n update`.

## Screenshots

Repeat and Recent Commands in the right-click menu, in both layouts, light and dark:

![Repeat and Recent Commands](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/bd2b7191ffe153b1ef5b8a1830f429a5ead34415/interactions/repeat-menu-both-layouts.png)

## Tests

Four new core tests in `chain.rs` (a closed room, a T that stops the walk and walls drawn backwards, walls on another level left out, the 512 cap), and thirteen new desktop tests (egui_kittest):
- `tests/fascia.rs`: a white-space click finishes Place Fascia; the first Esc ends the fascia, the second leaves the tool.
- `tests/gutter.rs`: the same for Place Gutter.
- `tests/sweep_edit.rs`: a click off every wall places no sweep and finishes the tool.
- `tests/sketch.rs`: Tab lights the four walls of a room and a click takes all four, joined, on the inside core face; a second Tab and moving off let the chain go; a chain picked from outside lands on the outer core face.
- `tests/repeat.rs`: Repeat [Place Wall] from the menu; Enter repeats; Recent Commands lists newest first and starts the one picked; nothing is offered before a tool was used; the tools started on one toposolid are left out; another project starts with nothing to repeat.

On this tip, the desktop's tests give 3,140 passed and 1 failed: the section box caps test, which needs a real graphics card and fails the same way on `main` with a software one. 196 related `bimcraft-core` tests pass (soffit, gutter, fascia, sketch, chain). `cargo fmt --check`, clippy on Rust 1.100 for the whole workspace, and `cargo i18n check` are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6JpRtPC9m8KFNZD6k
