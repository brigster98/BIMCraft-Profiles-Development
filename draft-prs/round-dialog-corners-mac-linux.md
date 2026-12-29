<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Seen running on Linux (Wayland and X11) with a software graphics driver. Nobody has seen it on a Mac or with a real graphics card yet; a look there is welcome. The full CI passed on every Linux and Windows job on the new main (#1279), run in our fork with #1258, #1265, #1268, #1269 and #1271 together (f7dc95da here), the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52484215825). It shows red only for its macOS jobs: one never got a machine, and the other failed one shortcut test of #1272, since corrected; its other 4,215 desktop tests passed._

**Depends on #1265.** The diff here includes its commit until it merges.

## In short

#1265 rounds a dialog's window in the Floating layout on Windows 11, where the system can do it. macOS and Linux have no such setting, so dialogs stayed square there.

This PR has the app round them itself on macOS and on Linux under Wayland: in Floating a dialog's window is see-through and its ground is painted with rounded corners, so the desktop shows through the four corners. In Compact it is an ordinary opaque square window, as before.

Linux under X11, Windows, and any machine drawing without a graphics card are left exactly as they are. X11 needs a compositor for a see-through window and there is no way to ask whether one runs; without one the corners would be black specks.

## What changed

- `own_window::Desktop` and `own_window::paints_round(desktop, processor)`: true on macOS and Wayland when the graphics card draws the window. `main.rs` sets `BimApp::round_windows` from it and, when it is on, makes the main window see-through.
- Why the main window: eframe gives every window the main window's kind of surface, so a dialog can only be see-through if the main window was made so. The main window then clears to nothing (`App::clear_color`) and, once it is up, is told it is opaque again (`ViewportCommand::Transparent(false)`), so the system need not blend it. Everything the main window paints is opaque anyway.
- `popup::Modal::show_own`: in Floating, when `round_windows` is on, the dialog's window is made `with_transparent(true)` and its ground is painted with `popup::WINDOW_RADIUS`; otherwise opaque and square, as today.
- `docs/areas/desktop.md` says which system does what.

## What was seen, and what was not

Seen here, on a Linux machine with no screen, the app drawing through Mesa's software Vulkan driver:

- Wayland (weston, and sway for the main window): Settings opens in its own window, round in Floating with the desktop showing through the corners, square in Compact. Pictures below.
- X11 (Xvfb): Settings opens in its own window and is square in both layouts, as intended.

Not seen yet, and worth a look before merging:

- **macOS**: it compiles and its tests pass, but nobody has looked at it. To check: the corners are round and clean, the window's shadow follows the round shape, and the main window looks and moves as before.
- **A real Wayland desktop with a real graphics card** (GNOME or KDE): the corners, and that the main window is as quick as before with the see-through surface.
- Floating views and floating palettes are not changed here; only dialogs.

## Pictures

![Wayland, Floating: Settings with round corners](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/round-corners/linux-wayland-floating.png)

![The same corner, enlarged: the desktop shows through](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/round-corners/linux-wayland-floating-corner.png)

![Wayland, Compact: Settings stays square](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/round-corners/linux-wayland-compact.png)

## Tests

- `a_dialog_s_window_is_see_through_and_painted_round_in_the_floating_layout`
- `a_dialog_s_window_is_opaque_and_square_in_the_compact_layout`
- `only_macos_and_wayland_on_a_graphics_card_paint_their_windows_round`

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8ieSYfB2DjMgKAkBd
