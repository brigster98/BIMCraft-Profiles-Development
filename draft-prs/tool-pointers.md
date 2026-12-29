<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Seen on a real Windows screen; nobody has tried the pointers on macOS or Linux yet, and a look there is welcome._

## In short

Today the pointer over a view is the same arrow whatever tool is in hand, so the only way to know which tool is ready is to look back at the ribbon or the status bar.

With this change the pointer says it. Most tools keep the system's arrow and show their own small icon beside it. Tools where that icon would only repeat what is being drawn (Section, Level, Grid, Detail Line and the like) show a crosshair with a dot at the point that clicks. Tools that cut (Split, a wall sweep's Modify Returns) show a small craft knife whose tip is the point that clicks.

Every tool is named in one list, so a new tool cannot be added without saying which pointer it shows.

![The arrow with the symbols of Wall, Door, Move and Copy beside it, the dotted crosshair and the craft knife](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tool-pointers/pointers.png)

Design drawings of the pointers, enlarged and at real size, not screen captures.

## What changes

- **One list.** `cursor::of` in `crates/ui-egui/src/cursor.rs` names every `Tool` with no catch-all: `Symbol(icon)`, `Cross`, `Knife`, or `Plain` for Modify. A new tool does not compile until it is added.
- **Arrow and symbol.** The arrow stays the system's own. The symbol is the tool's 16 point button icon, drawn below and right of the pointer in the view's ink with a rim of the view's ground, so it reads over a drawing in light and dark.
- **Crosshair and knife.** Both are drawn in code (`cursor/image.rs`, black with a white rim) and handed to the system as real cursors through egui's `set_cursor_image`, so they move with the hand and look the same on every system. Each is drawn once per screen scale and kept. Where a window cannot take a picture, the system's crosshair stands in.
- **Modify Returns** used to hide the pointer and paint a knife of its own a frame behind; it now uses the shared knife.
- **Views covered.** Plans, ceiling plans, the 3D view, sections and elevations, drafting views and sheets. Over a grip, a flip arrow or anything else that sets a cursor of its own, that cursor stays and no symbol is drawn.
- **Setting.** File > Settings > User Interface > Pointer turns the symbols off. It is on by default and kept in `settings.json`.
- Nothing of a view is rebuilt for the pointer: the symbol is a few lines on a layer over the view.

Not in this PR: the Family Editor's views, which hold their tools apart from `Tool`.

## Tests

- New window tests (`tests/cursor.rs`) for Modify, a tool with a symbol, the crosshair, the knife, leaving the view, the setting, the 3D view, tiled views and the start page; and tests of the two pictures (the dot at the hot spot, the gap, the knife's lean, nothing touching the picture's edge).
- The desktop crate's tests: 3,958 pass at the commit before the last; the 73 pointer and wall sweep tests were run again after it. 12 fail on this machine for want of a graphics adapter ("No adapter found"), with or without the change.
- Format and lint (Rust 1.100, `-D warnings`, whole workspace) are clean; the translation catalogs are refreshed.
- **Seen on a real screen on Windows only.** The pictures as system cursors were looked at by hand in a Windows build and looked right; they have not been looked at on macOS, X11 or Wayland. On Windows, X11 and Wayland they are drawn at the screen's scale. macOS sizes a cursor in points from one picture, so on a Retina screen both pictures will be soft. Worth watching there: flicker at the window's edge.
- The full CI ran in our fork at 53418f71: 11 of the 12 Linux and Windows jobs passed. The core on Windows was cut off at the old two hour limit, with no failed test; this PR changes only the desktop crate. Main (#1279) has been merged in since; [a full run on it](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fpr-1235) is going. [The runs](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/?query=branch%3AIPedrax-Test%2Ftool-pointers).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9G7JALex3vRTAxHs6
