<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A plan shows the studs of a framed wall. Today they vanish from the plan as soon as something else in it is edited: add a tag or
a note, and the studs of the other walls are gone until the whole plan is drawn from scratch.

This change keeps them.

The payoff: a framing plan stays right while you work on it.

## What was wrong

After an edit, a plan draws again only what changed and keeps the rest, putting the pieces back in order by the stage and the
element each was drawn for. The studs of framed walls were drawn without a stage or an element of their own, so they were all
counted as belonging to the last wall drawn, and were lost or put back with the wrong wall.

## The change

- `render.rs`: framed walls' members have a stage (`stage::MEMBER`) and are drawn for their own wall.
- `render/again.rs`: a test of framed walls edited around, and the standing "drawn again is the whole plan" test now has a framed
  wall, floor and roof. Both fail without the fix.

## Checks

- `bimcraft-core` library tests: 4,835 pass, 0 fail. The 56 hostile-input tests were left out of this run. The desktop's tests were
  not run.
- `cargo fmt --check`, clippy on Rust 1.100 for the whole workspace, and `cargo i18n check` are clean.
- Tried by hand in the desktop: the studs stay after an edit elsewhere in the plan.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6JpRtPC9m8KFNZD6k
