<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1061.** The diff here includes its commits until it merges. The last two commits are this PR's.

## In short

A plan needs the shape of every roof it shows from above, to hide what stands under it. Today it works all of them out again each time the plan is redrawn, even when the edit was a text note.

With this change each roof's shape is worked out once and kept. It is worked out again only when the roof itself changes, or its level, its type or the roof it runs into.

On a house with 22 roofs, with our other open PRs merged in, a plan redraws about 35 ms sooner after a small edit. That is this PR and #1106 together.

## What changed

- `derived/roofs.rs`: each roof's heights and pieces, kept with the model and shared by its copies, so an undo finds them there.
- Plans, and the part of them that hides what stands under a roof (`render/under_roofs.rs`), read what is kept.
- #1106 keeps the same shapes for roof hatches, on top of #1073. The first commit is the same in both, so they merge in either order.

## When it meets the roof PRs

Once #969 and the PRs after it are in, a roof can follow the walls it was picked on. What a kept roof is compared by must then also hold `roof_bearings` of the roof and of the roof it joins. A test fails if that is missed.

## Tests

- New: a plan drawn after a note, a moved wall or an undo works no roof out again, and one drawn after a change of slope, height or level works out only the roofs it changes.
- Every test passes on this commit, the sweep of every command with bad input included.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF63MVn1KDMUUFxGtuX
