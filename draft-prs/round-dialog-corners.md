<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Nobody has seen the round corners on Windows 11 yet; a look there is welcome. The full CI passed on every Linux and Windows job on the new main (#1279), run in our fork with #1258, #1265, #1268, #1269 and #1271 together (d99ad35d here), the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52484215825). It shows red only for its macOS jobs: one never got a machine, and the other failed one shortcut test of #1272, since corrected; its other 4,215 desktop tests passed._

## In short

In the Floating layout everything in the window is a rounded card, but a dialog (Settings, Type Properties, any pop-up) came up with square corners. That is because on the desktop each dialog is a system window of its own, and such a window is a plain rectangle.

This PR has a dialog's window ask the system for round corners when the layout is Floating, and for none when it is Compact, where square is right. Windows 11 has that setting and rounds the window itself. Other systems have no such setting, so nothing changes there.

A dialog drawn inside the main window, which is what the tests see, was round in both layouts. It is now square in Compact, so both kinds of dialog follow the layout.

## What changed

- `own_window::borderless`, which every window of the app's own goes through (dialogs, floating views, floating palettes), tells the window library whether new frameless windows should be round: `egui_winit::round_borderless(!style::compact())`.
- `vendor/egui-winit`: `round_borderless` and `rounds_borderless`, and one `#[cfg(target_os = "windows")]` block where the window's attributes are made, which calls winit's `with_corner_preference(CornerPreference::Round)` for a window with no decorations. egui's `ViewportBuilder` has no word for this, which is why it sits in the vendored copy. It is the second change there, noted in `Cargo.toml` and `docs/areas/packaging.md`.
- `popup::studio_frame`: the corner radius is the layout's (12 in Floating, 0 in Compact).
- The window stays opaque and is painted square as before; the system cuts the corners. Nothing depends on see-through windows, which the processor's renderer could not draw.

## Not seen on a real screen yet

The round corners come from Windows 11 itself, and I had no Windows machine to look at them on. What was checked: the tests below, and that the changed library compiles for Windows (`cargo check -p egui-winit --target x86_64-pc-windows-gnu`). Someone on Windows 11 should open Settings in each layout before this merges. Two things to look at there: the corner radius is the system's (about 8 px), smaller than the cards' 12, and the dialog's own one pixel outline is cut at the corners, where the system draws its own border.

On Windows 10, macOS and Linux the windows stay square. Rounding them there needs see-through windows, on both renderers, which is a larger change and not part of this.

## Tests

- `a_dialog_is_square_in_the_compact_layout`
- `a_window_of_the_app_s_own_asks_for_round_corners_only_in_the_floating_layout`
- `embedded_type_properties_keeps_its_rounded_corners` (already there) still passes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8ieSYfB2DjMgKAkBd
