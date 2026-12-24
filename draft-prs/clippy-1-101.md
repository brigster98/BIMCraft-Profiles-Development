<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Rust 1.101 came out today, and the checks here always use the newest version. Its Clippy flags 15 places in the code on main that 1.100 accepted.

Every pull request whose checks start from now on fails at Clippy, whatever it changes, and its tests don't run. This fixes those places. Nothing the app does changes.

## What changed

- Nine `bool::then` closures that only put values together are now `then_some`. All of them are plain arithmetic on numbers, so working them out early costs nothing and can't fail.
- Five `selection.as_slice().first()` are now `selection.first()`.
- `commands.rs` has a small test module in the middle of the file, which is a new warning. It is allowed where `lib.rs` names the module. Moving it to the end of the file would shift the line numbers in all the translation catalogs and clash with every open pull request that touches them.

No line moves in any file with translated words, so the catalogs are unchanged.

## Not in this PR

Lines that open pull requests add themselves and 1.101 flags. Those are for each pull request to fix.

## Tests

- Clippy 1.101 passes on the whole workspace, `cargo fmt --check` and `cargo i18n check` too.
- The test suites haven't been run here. They run in this pull request's checks.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7chymj6hWwrgiMgbg
