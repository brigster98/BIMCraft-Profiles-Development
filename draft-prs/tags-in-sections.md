<!-- claude-projects-attribution: {"github_login":"brigster98"} -->


## In short

Today a BIMCraft tag can only go on a floor plan. `tag {ids, view}` ignores the view, so there's no way to mark the windows on an elevation or a door in a section, which every drawing set does.

This PR lets a tag go in a section, an elevation, or a callout of one. It points at its element's middle as that view sees it (a window's tag sits on the window), it's drawn only in that view, and it moves when the element moves. Tag All works there too and tags the doors and windows the view actually sees.

The payoff: window and door marks on elevations and sections that stay right when the design changes, the same as in plan.

Closes #894. Tag Orientation (#873, from #961) is in `main` now. This builds on it and on #961's small Options Bar separators, which are still waiting in #961.

## What it adds

- `Tag.view` may name a section, an elevation, or a detail of one (`Model::vertical_view`). The tag's `offset` is then in that view's drawing plane: along its line from its start, and up, in mm, the same as its notes and spot elevations. No format change: the field already existed.
- `Model::tag_point`: where a tag points in the model, by category: a door's or window's middle, half way up its opening; a wall's middle, half way up; a column's; a run's middle; a component's box's middle; anything else at its plan anchor on its level.
- `Model::tag_anchor`: that point in the tag's own view (its host's plan anchor in a plan). `elements`' `at`, `move` and a host's move all go through it, so a tag follows its element in an elevation the same way it does in plan.
- `Model::tag_seen_in`: whether the view sees the host (along its line, between its near and far clips, inside its crop, shown by its graphics). `tag` refuses what the view doesn't see, and the view draws the tag only while it does.
- `render::section_finish` draws the view's own tags through the same `tag_at` as the plan. Horizontal and Vertical work as in plan. Model lies along a run's slope as the view sees it, and is level for everything else.
- `tag {view}`: `view` by name, id or GUID. Refused when it's a plan (plans go by `level`), together with `level`, or with `ceiling`. Without ids, Tag All takes the doors and windows (or `category`) the view sees that have no tag in it. A door's or window's tag sits on it by default; anything else's goes 400 mm up and to the right.
- A callout of a section is its own view and has its own tags; the parent's tags aren't drawn in it. Revit's tags are view-specific the same way.
- Desktop: the Tag tool works in a section's or elevation's canvas. A click on an element tags it in that view, its head where the click is (as Revit's), with the Options Bar's Leader, Label and Orientation. Follow-up: the live preview that follows the cursor in plan isn't drawn in sections yet.
- Docs: `docs/areas/desktop.md` (tags).

## How Revit does it (sources; nothing copied)

- [Tag by Category](https://help.autodesk.com/cloudhelp/2026/ENU/Revit-DocumentPresent/files/GUID-D0F587E1-863F-4BDB-8347-2D018EE2406F.htm): pick an element to tag it in the view, with orientation and leader.
- Tags belong to one view, are hosted by their element, move with it, and are deleted with it.
- In sections and elevations, a tag offers Horizontal and Vertical; Model came in later versions ([Autodesk forum](https://forums.autodesk.com/t5/revit-architecture-forum/rotation-of-generic-annotation-at-sectiton-elevation-views/m-p/11518854)).

## Tests

- `crates/core/src/tag_section_tests.rs`:
  - A window tagged in an elevation sits on the window (its `at` and the pixels of its box) and is drawn in what a sheet draws.
  - It follows the window when the window moves, keeps its own move, undoes, and is deleted with the window.
  - It isn't in the plan, the plan's tag isn't in the elevation, and neither is in another section that sees the window.
  - Vertical in an elevation.
  - Tag All in an elevation tags only what's inside its far clip, then reports nothing to tag; tagging an unseen door is refused.
  - Tag All by category in a section, and the view given by name.
  - Hostile `view` values are refused and leave the model unchanged.
  - A tag whose element moves out of the view is kept but not drawn, and is drawn again when the element comes back.
  - A tag in a callout of an elevation is placed through its parent's drawing plane, is drawn in the callout and not in the parent, and Tag All there keeps to the callout's region.
- `crates/ui-egui/src/tests/annotation_views.rs`: the Tag tool now tags in a section and in an elevation, alongside the other annotation tools, its head at the click, and the tool's prompt there says what a click does instead of "plan views only".

## Pictures

![Tags in an elevation](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tags/tag-in-section.png)

The South elevation with the Tag tool: a door and a window tagged on their openings, and the new prompt in the status bar.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
