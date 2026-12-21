<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
## In short

Thank you for taking the fascia into `main` in batch 19. Since then this branch has had main merged into it, so what's left here is one small follow-up.

When you select a fascia, its Properties now sit under group headers (Constraints, Dimensions, Identity Data), the same way a wall sweep's and a soffit's do. Its offsets and Length now show their unit instead of a bare number.

It is ready for review. Against `main` 77029ecb the diff is `orbit/fascias.rs`, its desktop test in `tests/fascia.rs`, and catalog line references.

## What it changes

- `crates/ui-egui/src/orbit/fascias.rs`: the selected fascia's rows are grouped under headers, and the offsets and Length are shown with `Units::with_unit`, as a soffit's rows are.
- `crates/ui-egui/src/tests/fascia.rs`: the test now checks the headers and the units.
- `translations/`: `cargo i18n update`, source-line references only.

## Pictures

![A selected fascia's Properties](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/fascia/fascia-properties-headers.png)

A selected fascia: Constraints (the two profile offsets and the angle), Dimensions (Length) and Identity Data, with units.

## Checks

- 101 desktop fascia, roof and category tests pass on bd6c4b65.
- Rust 1.100 clippy is clean on the workspace, and `cargo i18n check` passes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7qmYLsCy1T6D5XKvz
