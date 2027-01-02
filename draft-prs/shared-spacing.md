<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A system of beams and a row of trusses both stand members side by side at a spacing, and each had its own code for it. With this PR both use one function, which gives the positions as plain numbers between two limits.

Nothing moves: every beam and every truss stands where it stood before.

It is the first step agreed on in #1366. Trusses can then become a member type of the Framing System on top of it.

## What it does

`framing/spacing.rs` is the code of `beams::lines` that worked out the positions, moved into a place of its own:

- `Spacing { each, rule, layout }` has the spacing, **Fixed** or **Maximum**, and whether fixed centres are measured from the start, the end or the middle.
- `Spacing::between(first, last)` gives the positions strictly between two limits. Whether a member stands at a limit is left to the caller.
- `Spacing::spaces(span)` says how many spaces that is, so a caller can refuse a layout that is too big before asking for it.

Each side keeps what is its own:

- **Beams** keep their insets, the edge members of a Framing Rule, the limit of 5,000, and cutting each line to the contour and its holes.
- **Trusses** keep one at each end, the check that stands the last regular truss against the end one when they would overlap, fitting each one to the roof, and the callout's count. They ask for fixed centres from the start. Equal bays (**Maximum**) are now one setting away, but this PR doesn't offer them.

`SpacingRule` is still found at `beams::SpacingRule`, so nothing that uses it changes. Nothing in the file format changes.

## Tests

New tests cover fixed centres from the start, the end and the middle, equal spaces under a maximum, and spans that are empty, endless or vast.

I also compared the old and the new code on 1.5 million random rows of trusses and 3 million random bays of beams, in millimetres and in feet. Every position was the same.

Every Linux and Windows job passes in [a full run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/53312129859) in our fork.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8zfbu1qapduRA8Wed
