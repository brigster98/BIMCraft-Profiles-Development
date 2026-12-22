<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #967** (framing callouts and tags). Please take that one first. The diff here includes its commits until it lands. #969, #970 and #971 build on this one.

## In short

A framing plan names more than a member's size. It gives the lumber's species and grade (for example DF-L No.2), and each header over a window or door gets its own callout and a line in a header schedule. Today BimCraft's framing types have no species or grade, and a header can't be tagged or scheduled.

This PR lets a framing type name its species and grade, and every framing tag and callout prints them after the size: "2x10 DF-L No.2 JOISTS @ 16" O.C.". A header rule names its size, so a header's tag reads "(2) 2x10 HDR". The Framing Members schedule gains Size, Species, Grade, Plies, Mark, Opening and Header Length. Filtered to headers, it is the header schedule.

The payoff: the plan carries the information the engineer stamps and the framer orders from. All of it is text the engineer gives. BimCraft doesn't size anything.

The second of two framing-plan PRs; the three after it improve roofs.

## What it adds

- `FramingType` takes `species` and `grade` (free text). Tags and callouts write them after the size.
- A header rule takes `size`. A header reads the size of the rule its opening's width picked, so two rules alike in depth (a 2x10 up to 4'-0" and an LVL above it) read apart. `framing::header_rule` and `header_bearing` are shared by the wall's framing and the header tag.
- The Framing Members schedule offers Size, Species, Grade, Plies, Mark, a wall header's Opening (the window's or door's mark, else its type's name) and Header Length.
- A beam's tag reads its type.

## Tests

Species and grade in tags and callouts, a header's size from the rule its width picked (two rules alike in depth), header tags, the schedule's new fields and the Opening read from a mark. The full core suite passed on 6e292d45. Since then, 312 framing, schedule and roof tests passed on bc84fd16, and workspace clippy is clean.

## Pictures

![Header tags in plan](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/roofs/header-tags.png)

Header tags read the size the opening's width picked, such as (2) 2x10 HDR.

![Headers schedule](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/roofs/header-schedule.png)

The Framing Members schedule listing headers with their size, plies, opening and length.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8zfbu1qapduRA8Wed
