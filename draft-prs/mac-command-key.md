<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_It compiles on macOS, where an earlier run of the desktop tests failed one shortcut test, since corrected and not run on a Mac again. Not seen on a Mac yet; a look there is welcome. The full CI passed on every Linux and Windows job on the new main (#1279) at 3a73472b, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52504149600). It doesn't show green because its macOS jobs never got a machine._

## In short

Menus, tooltips, the status line and the Keyboard Shortcuts window write shortcuts as `Ctrl+S` on every system. On a Mac the key that does it is Command, so the labels named a key the user does not press.

This PR rewrites what is shown on a Mac, in one place: `Ctrl+S` reads `Cmd+S`, `Alt+Enter` reads `Option+Enter`, and "Ctrl adds" in a hint reads "Cmd adds". Windows and Linux show exactly what they show today.

Nothing about how keys work changes, and neither do saved shortcuts or shortcut files, which keep `Ctrl+S` on every system.

## What changed

- New `crates/ui-egui/src/keys.rs`: `shown_on(text, mac)` is the pure rule, `shown` applies it for the system the app runs on, `kept` does the same for texts that live as long as the app (it keeps each rewritten text, so nothing is rewritten each frame). A key is read only as a word of its own, so `Controls`, `Alternate` and `AltGr+Ą` are left alone.
- `lang::t` passes its result through `keys::kept`, so every translated text is covered, in every language, without touching the ~120 places that write `Ctrl`.
- The places that build a label without `t`: `ShortcutSet::hints` (tooltips, Find's list, menus), the right-click menu's Cut, Copy and Paste, the Find button's hint, and the Keyboard Shortcuts window's chips and messages.
- `shortcuts::display_binding`, the canonical form that files and settings hold, is unchanged.
- `docs/areas/shortcuts.md` has a section on it.

## Words, not the ⌘ sign

The Start page and Welcome wrote `⌘N` and `⌘,` on a Mac. The fonts the window carries (Plex Sans, with egui's Ubuntu-Light and icon font behind it) have no `⌘` and no `⌥`: drawing `⌘` in a test stops with "No glyph for ⌘ (U+2318) in Proportional. Installed fonts: plex-sans, Ubuntu-Light, egui-icons". A system font put behind them for Chinese or Korean may happen to have it, but nothing promises that. So this PR writes the words `Cmd` and `Option` everywhere, and those three places now go through the same rule and read `Cmd+N` and `Cmd+,`. If a Mac does draw the signs today and they are preferred, the rule is one function to change. `orbit.rs` still labels its orbit keys "Command ⌘" and "Option ⌥" in Settings; I left those for someone who can see them.

## Not seen on a Mac

I have no Mac. Someone with one should look at: a tooltip with a shortcut, the right-click menu, the Find button, the Start page and the Keyboard Shortcuts window. One thing to watch: a text that names a key and is also used to look something up by its words would no longer match on a Mac; I found none.

## Tests

- `keys::tests::windows_and_linux_keep_ctrl_as_it_is_written`
- `keys::tests::a_mac_names_command_for_ctrl_and_option_for_alt`
- `keys::tests::a_mac_rewrites_the_keys_inside_a_sentence_and_in_other_languages`
- `keys::tests::a_mac_leaves_what_only_looks_like_a_key`
- `keys::tests::a_kept_text_is_written_once_and_handed_back`

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8ieSYfB2DjMgKAkBd
