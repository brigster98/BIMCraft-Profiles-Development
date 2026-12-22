<!-- title: New Family: keys typed in the dialog no longer start tools behind it -->
## In short

With the New Family dialog open, the keyboard still belongs to the project behind it. Type W and A and the Wall tool starts behind the dialog.

With this PR the dialog has the keyboard while it is open, as the other dialogs do. Esc closes it.

## What it changes

- `BimApp::keys_taken`, the list of dialogs that hold the keyboard, was missing this one.

## Tests

`new_family_has_the_keys_while_it_is_open_and_esc_closes_it`, written first and seen failing.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF63MVn1KDMUUFxGtuX
