<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

On a sheet, a view under the pointer turns blue all over today. Every line takes the hover colour, and every filled shape takes one pale tint, the view's white ground with them. So the solid shapes in the view vanish into the ground: elevation and section arrows, the level mark's triangle, the grey of the inner walls.

Now the view keeps its own colours, and a border three points wide goes round it: light blue under the pointer, the deeper selection blue when it is selected. Placed schedules and tables get the same border.

The view reads as it will print while you point at it, and it is still plain which one a click would take.

## Pictures

![The sample house's plan on its sheet with a light blue border round it, its arrows and fills as drawn](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sheet-borders/pr-hovered-light.png)

Under the pointer. The arrows, the section mark and the wall fills stay as drawn.

![The same plan with a deeper blue border and a thin box round its title](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sheet-borders/pr-selected-light.png)

Selected.

![The pointer on the view's title: the title has the thick border and the view a thin line](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/sheet-borders/pr-title-light.png)

On the title, which a drag moves alone, the two weights swap.

## What changes

- **A border, not a tint.** A view, a placed schedule or a table on a sheet draws in its own colours whether the pointer is on it or it is selected. The border follows the view's frame (`sheet::corners`): its crop, or all it draws where it has none, with the annotation its margins keep, turned as the view is. All of the border is outside the frame, so a crop line at the edge still shows.
- **The same width at any zoom.** Three screen points, however far in or out the sheet is.
- **The title.** A thin box goes round a view's title in the same colour. With the pointer on the title itself the title takes the border and the view the thin line, since a drag there moves the title alone.
- **Notes, tags and other annotation** on the paper light as ink, as they do in a plan. Nothing changes for them.
- **Zoomed in past its edges.** Where a lit view covers the whole pane, the border runs along the inside of the pane, so a selected view still says it is selected.
- **No work while the pointer moves, and none added to a redraw.** The sheet's drawing now lists each view's frame and title box (`Drawing::frames`, `sheet::Frame`), taken from the framing it makes anyway, so no view is framed a second time. Hovering asks the model nothing.
- **Dragging asks nothing either.** The frame that follows a dragged view, a dragged title's box and Rotate's turning frames read the kept frames. They asked the core for a fresh framing every frame of the drag before, which for an elevation of a big model is a wait.

The core gains `sheet::Frame` and the `frames` list on a drawing; the rest is `crates/ui-egui/src/paper.rs`. The colours are `lit_pal`'s hover and accent, so they follow whatever the paper's palette is.

## Tests

- `a_view_on_a_sheet_under_the_pointer_keeps_its_colours_inside_a_border`: pixels of the window for a plan and a schedule. Nothing inside the frame changes on hover or selection, and the border is there in the right colour.
- A turned view's border turns with it; a table keeps its colours inside its border; one view under the pointer and another selected have a border each; a selected view zoomed past its edges has its border along the pane.
- `the_frames_are_worked_out_with_the_drawing_and_not_as_the_pointer_moves`.
- Core: `a_sheets_drawing_lists_each_views_frame_and_title_box` (the listed frames equal `sheet::corners` and `sheet::title_bounds`, for a turned view and a table).
- `sheet_border_shots` (ignored) writes the pictures above.
- The full CI passed on every Linux and Windows job at e5d578bf, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52240854442). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7PL4HJsUQiz2rQwnJ
