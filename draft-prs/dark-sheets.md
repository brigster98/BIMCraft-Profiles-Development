<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today a sheet is white in every theme. That is right for checking what prints, but in a dark window a full white page is a bright rectangle to work on for hours.

This adds a **Dark Sheets** tick box under the themes (View > Dark Mode, and Settings > User Interface). It is off at first, so nothing changes until someone asks. Ticked, a sheet is drawn with the dark canvas's paper and ink, the same way a plan already is.

It only changes the screen. PDF, PNG, print and the Export dialog's preview stay white, because the core never hears of the setting.

![A sheet in the dark theme, white as today and dark with Dark Sheets ticked](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dark-sheets/white-over-dark.png)

The dark theme: above, a sheet as today; below, with Dark Sheets ticked.

![The Dark Mode menu with Dark Sheets ticked under the themes](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dark-sheets/menu.png)

## What it does

- A sheet, and what is drawn as one (a graphic schedule, a column schedule, a rebar detail), takes the canvas's ground and ink when Dark Sheets is ticked and the canvas is dark.
- A section's, an elevation's, a detail's or a hidden-line 3D view's picture swaps paper and ink, as a section view does on a dark canvas. A shaded 3D view keeps its colours on the dark ground. A photo or a placed picture is shown as it is.
- "Dark UI, Light Canvas" and the light theme keep sheets white, ticked or not.
- What is hovered or selected on a dark sheet is lit in the dark palette; on white paper it stays as #568 made it.
- The setting is `dark_sheets` in `settings.json`; an older file, or nonsense in the key, leaves sheets as they were.

## Kept drawings

The sheet's drawing is not made again when the look changes: only its pictures are sent to the graphics card again, once for a ground. A pan or a zoom draws and loads nothing (`a_dark_sheets_section_picture_is_made_dark_once_and_neither_drawn_nor_loaded_again_by_a_pan`).

## Where

- `style::sheets_dark`, `canvas::sheet_paper`, `Place::dark` / `Place::white`: what a sheet's paper and ink are on screen.
- `paper::for_dark`: a picture's pixels for dark paper.
- `tests/dark_sheets.rs`: five tests, and `dark_sheet_shots` for pictures in both layouts.
- `docs/areas/desktop.md`: the write-up.

## Checks

On main cd72e63d: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo i18n check` pass. The `dark_sheets` tests and 243 sheet, paper, export and schedule tests of the desktop pass. The core is untouched.

The full CI passed on every Linux and Windows job at 24d91032, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52295677834). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7CGYegds34CjQMVRs
