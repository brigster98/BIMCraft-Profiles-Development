<!-- title: Legends show each type's own pattern and layers (#807) -->
## In short

A legend is meant to show what each type looks like, but every sample was the same: an empty box with a line through it.

With this PR a filled region's sample is its own pattern in its own colours, and a wall's, floor's, roof's or ceiling's sample is its layers as a section cuts them.

For #807.

![Above: before. Below: with this PR.](https://raw.githubusercontent.com/brigster98/bimcraft-profiles-development/pr-assets/small-bugs/legend.png)

Above: before. Below: with this PR.

## What it changes

- `render::type_sample` draws a type's sample with the same code that draws filled regions and cut layers, so a legend and a drawing match.
- Patterns that are real sizes, such as brick or paving, are drawn as they look at 1:50, or one brick would fill the whole box.
- The box fits the row's height, and a legend is never narrower than its own title.
- The legend dialog's Category is a drop-down of names. It was a text box that took only the program's own word for a category, so a legend of filled regions needed `region` typed in.
- With the Legend, TextTable or Note Block tool on a sheet, the status bar asks for a click on the sheet; it used to say the tool works in plan views.
- A type with neither, such as a door, keeps the struck box.
- A new legend has a Thickness column only where the category's types have a thickness. Changing a wall legend to filled regions in the editor drops the column, which used to stay empty.
- A paragraph in `docs/areas/schedules.md`.

## Tests

In `table_tests.rs`, `a_legend_of_filled_regions_shows_each_type_s_pattern_in_its_colour` and `a_legend_of_walls_shows_the_layers_each_type_is_built_of`, written first and seen failing; in the desktop, `a_legends_category_is_picked_from_a_list_of_names`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF63MVn1KDMUUFxGtuX
