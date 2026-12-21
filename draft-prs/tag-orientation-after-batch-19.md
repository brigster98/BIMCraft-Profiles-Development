<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
## In short

Thank you for taking tag Orientation (#873) into `main` in batch 19. This branch has had main merged into it since, so only a small follow-up is left.

On the Tag tool's Options Bar, Orientation, Leader and Label now have separators between them, the way the Dimension tool's Prefer and Place settings do. That way each setting reads as its own group.

It is ready for review. Against `main` 77029ecb the diff is 3 lines in `crates/ui-egui/src/lib.rs` plus catalog line references.

## Pictures

![The Tag tool's Options Bar](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/tags/tag-options-bar.png)

Orientation, Leader and Label, each set apart by a separator.

## Checks

- Rust 1.100 clippy and fmt are clean, and `cargo i18n check` passes.
- 31 core and 4 desktop tag tests pass.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
