<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

When a dimension is too narrow for its number, the number moves out past the witness line. That can be turned off, but only one dimension at a time.

With this it is also a setting of the dimension type, so a whole project can be set once. One dimension can still differ from its type.

![Type Properties with the new row, and the same drawing with the type's setting on and off](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dimension-text/type-outside-light.png)

<details><summary>In the dark theme</summary>

![The same in the dark theme](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/dimension-text/type-outside-dark.png)

</details>

## What changes

- **Type Properties** has Move Narrow Text Outside, under Text Offset. So have a custom standard's dimension type and the `dimension_type` command (`auto_text_outside`).
- **A dimension follows its type.** Its own tick in Properties shows what it does now. Ticked differently from the type, it keeps that whatever the type is set to later. Ticked the same as the type, it follows the type again.
- **Older files open as they were.** Their types move narrow numbers out, and a dimension that had it turned off keeps it off.
- **The file format goes to 59.** An older build would drop the type's setting and move the numbers back out, so it says the file is newer instead.

## Checked

The engine's tests round dimensions, file formats, headings and standards pass (225), and so do the window's round dimensions and standards. New ones cover the type turned off and on, one dimension that differs, going back to the type, saving and opening, and the row in Type Properties. Clippy, formatting and the translation check are clean. Tried by hand, and looked at in light and dark. The full CI passed on every Linux and Windows job at 26e31278, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52399614062). It doesn't show green because one macOS job was cut off at its two hours, with no failed test, and the other never got a machine. Main (#1279) has been merged in since; [a full run on it](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fpr-1260) is going.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9THzwg3t767GbRUUB
