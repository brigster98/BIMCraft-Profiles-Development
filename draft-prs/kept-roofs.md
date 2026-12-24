<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1061.** The diff here includes its commits until it merges. The two commits about roofs are this PR's. It also carries #1122's one commit, so the checks can run.

## In short

A plan needs the shape of every roof it shows from above, to hide what stands under it. Today it works all of them out again each time the plan is redrawn, even when the edit was a text note.

With this change each roof's shape is worked out once and kept. It is worked out again only when the roof itself changes, or its level, its type or the roof it runs into.

On a house with 22 roofs, with our other open PRs merged in, a plan redraws about 35 ms sooner after a small edit. That is this PR and #1106 together. This PR alone, on 24 simple roofs: from about 1.6 ms to 0.6 ms. The saving grows with how complicated the roofs' outlines are.

## What changed

- `derived/roofs.rs`: each roof's heights and pieces, kept with the model and shared by its copies, so an edit of anything else, or undoing one, works no roof out again.
- Plans, and the part of them that hides what stands under a roof (`render/under_roofs.rs`), read what is kept.
- #1106 keeps the same shapes for roof hatches, on top of #1073. Both start from the same cache. #1106 adds one more part to `derived/roofs.rs`, so whichever merges second keeps the longer version of that file.

## When it meets the roof PRs

Once #969 and the PRs after it are in, a roof can follow the walls it was picked on. What a kept roof is compared by must then also hold `roof_bearings` of the roof and of the roof it joins. In tests, the heights kept are checked against the roof worked out again each time they are read, so a test that moves such a wall should catch it if that is missed.

## Tests

- New: a plan drawn after a note, a moved wall or an undo works no roof out again, and one drawn after a change of slope, height or level works out only the roofs it changes.
- The engine's tests pass, the sweep of every command with bad input included, and so do its whole-program tests. The desktop's own tests weren't run here on these two commits: they change nothing in the desktop.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF63MVn1KDMUUFxGtuX
