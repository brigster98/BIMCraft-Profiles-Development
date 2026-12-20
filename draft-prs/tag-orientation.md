<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Today every BIMCraft tag is drawn level on the screen. On a wall that runs at an angle, or up the page, a door's or window's mark sits across the wall instead of along it, and there is no way to turn it.

This PR gives tags Revit's **Orientation**: Horizontal (the default, so existing projects look the same), Vertical, or Model, where the tag lies along what it names (a door's wall, a wall, a pipe or beam, a column's or component's angle) and turns when that turns. Whatever the orientation, the lettering reads from the bottom or the right of the sheet, never upside down, and the box or hexagon turns with it.

The payoff: marks that read along angled walls, and plans turned to true north (or to an escape route, as the commenter on #873 needs) whose tags still read level or upright.

Closes #873. Based on main at `d7535715`.

## What it adds

- `Tag.orientation`: `horizontal` (default, not written to files), `vertical` or `model`. Format 22, no bump: an earlier build of 22 refuses a tag with the field; a file without it needs no step (note by `FORMAT`).
- `Model::tag_direction`: the way a tag's host runs in plan, by category (a door's or window's wall at the opening, a curved wall's tangent, a wall's or run's line, a column's or component's angle). None for a room or a floor.
- `render::tag_turn`: the one place the turn is worked out. Horizontal and Vertical are the view's, so they stay level and upright in a turned plan; Model adds the view's turn and is made readable by the existing `upright`.
- `render::tag` draws the box or hexagon and the lettering turned, so picking hits the turned box.
- `tag {orientation}` (and Tag All) and `modify {orientation}`; an unknown value is refused, listing the three. `tag` now runs `only()`, so parameters it used to ignore silently are refused, naming the ones it takes. A Model tag of a room or floor reads level, and the reply's `warnings` say which. `elements` reports `orientation`, and a Model tag's `turn`.
- Desktop: Orientation on the Tag tool's Options Bar (Revit has it there) and in Properties under Graphics; Space switches Horizontal and Vertical in the Tag tool and on a selection that is only tags, as Revit's Spacebar does.
- Not built: Revit's free **Angle**. Model plus readable lettering covers the issue; Angle can come later if wanted.

## How Revit does it (sources; nothing copied)

- [Change the Orientation of a Tag](https://help.autodesk.com/cloudhelp/2025/ENU/Revit-DocumentPresent/files/GUID-54136AF5-E395-4FD4-973D-E2A47EF7B284.htm): Horizontal (default), Vertical, Model.
- [Tag Instance Properties](https://help.autodesk.com/cloudhelp/2026/ENU/Revit-DocumentPresent/files/GUID-AB361E4D-B3DE-4CC2-A658-88DACCA978EC.htm): Orientation and Angle; Spacebar switches horizontal and vertical.
- [TagOrientation (API)](https://help.autodesk.com/cloudhelp/2026/ENU/Revit-API-MainReference/files/html/0f1faf70-46a4-71a1-63c0-3425dfc691a0.htm): Horizontal, Vertical, AnyModelDirection.
- [Rotate Tag with Component](https://help.autodesk.com/cloudhelp/2021/ENU/Revit-DocumentPresent/files/GUID-A7A7A40D-C288-4919-879C-9A6C8A113BB4.htm): a tag family's switch to turn with its element; room tags don't. BIMCraft has no tag families, so this and Model are one field.

## Tests

- `crates/core/src/tag_orientation_tests.rs`: default and vertical boxes (pixels), a turned view, Model on walls at 30°, 45°, 150° and every quadrant (readable), following a rotated wall, a room's level fallback and warning, undo/redo, Tag All, picking the turned box at its corner, hostile values refused with the model unchanged.
- `crates/ui-egui/src/tests/tag_orientation.rs`: the Options Bar drop-down, Space in the tool, Space on selected tags (one undo step), Space with a door in the selection left to the door.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
