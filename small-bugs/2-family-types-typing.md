<!-- title: Family Types: keep a value as it is typed -->
## In short

In a project in feet and inches, values can't be typed in Family Types. Type `3` on the way to `3 1/2"` and the field turns into `3'-0"` at once, with the cursor in the middle of it, so the rest of what you type lands in the wrong place.

With this PR the field keeps what you type until you leave it, and then shows it the way the project writes a length.

![Above: before, 3 1/2" typed into Width. Below: with this PR, typed into Reveal.](https://raw.githubusercontent.com/brigster98/bimcraft-profiles-development/pr-assets/small-bugs/family-types.png)

Above: before, `3 1/2"` typed into Width. Below: with this PR, typed into Reveal.

## The cause

The field's text was made again from the stored value on every frame, and every key stored a new value.

## What it changes

- The dialog remembers the text being typed (`Typing`) while its field has the keyboard. The draft still takes the value at every key, so OK and Apply work with the cursor still in the field.
- Undo, or picking another type, shows the value itself again.
- A line in `docs/areas/families.md`.

## Tests

`a_value_typed_a_key_at_a_time_stays_as_typed_until_the_field_is_left`, written first and seen failing. The other tests of the dialog enter a whole value in one go, which is why they passed.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF63MVn1KDMUUFxGtuX
