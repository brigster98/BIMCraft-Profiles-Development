<!-- title: Type properties: one OK is one undo step -->
## In short

Select a wall, open its type's properties, make a duplicate, change its thickness and press OK. Undoing that OK takes two presses, because it made two steps: one for the type and one that gives the wall the type. A level does the same on every OK.

With this PR one OK is one undo step, for walls, floors, doors, windows, components, levels, grids, dimensions, sections, elevations and the other types edited this way.

## What it changes

- `BimApp::exec_type` and `run_type_commands_for` run the type's change and the elements' new type as one step named "Type Properties", all or nothing. A plant type's values go in the same step.
- If the change is refused, nothing is kept, and the dialog stays open with what was typed.
- Left as they were: framing types and framing systems, whose systems are laid again in between, and walls given a curtain wall type while their location line is inside them, where the app asks which face first.

## Tests

`ok_in_a_type_dialog_changes_the_type_and_the_elements_it_was_opened_for_as_one_undo_step` for a level, `a_duplicate_edited_and_given_to_the_selection_is_one_undo_step_for_a_wall_and_for_a_component`, and one more check in `a_duplicated_beam_type_keeps_its_shape_and_its_material`. Written first and seen failing.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF63MVn1KDMUUFxGtuX
