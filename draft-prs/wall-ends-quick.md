<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Since walls got build-ups by phase, a plan with dimensions takes nearly twice as long to draw. To find where a wall's end stands, the engine first asks how thick the thickest wall is, and it read every element in the project to answer. Each dimension that measures to a wall asks that several times.

With this PR it reads only the wall types and the walls that have a build-up of their own, which the model already lists. The answer is the same, so nothing looks different.

The bigger the project and the more dimensions in it, the more it saves.

## Timings

The small sample tower with one storey, its annotation and its sheets, at the optimisation CI builds with:

| | before build-ups by phase (b367045d) | main (5a39982d) | this PR |
| --- | --- | --- | --- |
| Drawing its 2 annotated plans | 0.08 s | 0.15 s | 0.09 s |
| Drawing 5 plans with the sheets made | 0.22 s | 0.41 s | 0.23 s |
| Making the tower with its sheets | 3.1 s | 3.7 s | 3.3 s |

`walls.rs` hasn't changed between 5a39982d and the main this is based on.

## What it does

`arms` and `joined_perpendicular_in` in `walls.rs` each had the same search. It is now one function, `thickest`, which reads `Lookup::composed`.

## Tests

A new test gives a wall a build-up thicker than every type and checks the answer against reading the whole model, then takes the build-up away and checks again.

Every Linux and Windows job passed in [a full run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Fwall-ends-quick) of this commit in our fork.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8zfbu1qapduRA8Wed
