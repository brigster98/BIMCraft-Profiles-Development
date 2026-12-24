<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Draft. On main, depends on nothing.**

## In short

Every layer of a wall, floor, ceiling or roof type has a GUID, which should never change. Today, putting a layer in front of the others hands each of them its neighbour's: the new sheathing takes the brick's, the brick the studs'.

Now each layer keeps its own when others are added, removed or moved round it. Nothing in main points at a layer yet, but dimensions to the stud face (#955) and material tags (#1084) do, and would point at the wrong one.

## What it does

- A layer given without its id or GUID is matched to the old one it is: first by function and material, then by place.
- A layer given by its id alone, or its GUID alone, keeps both.
- Turning an assembly inside out keeps every layer.
- Inserting a layer in Edit Assembly leaves the others the layers they were.

## Tests

- 195 engine tests of layers, types and the library passed. A new one covers layers put in front, taken out, thickened, changed and turned inside out. A window test covers Insert in Edit Assembly.
- The full engine suite: 5,190 passed, none failed. The full desktop suite: 3,109 passed; one fails, a graphics card test that also fails on this machine without these changes.
- **Still running:** the sweep of bad input over every command. This stays a draft until it passes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
