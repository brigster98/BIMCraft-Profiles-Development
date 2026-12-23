<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A material can have a surface pattern, such as brick courses, siding or shingles. Today it shows on floors in plan and on painted families, but a wall or a roof in an elevation comes out blank whatever its material says.

With this PR, walls, roofs, floors and ceilings show the pattern of their outermost layer, or of the paint over it, in every elevation and section. Whatever stands in front hides it, openings leave it out, and roofs and angled walls are foreshortened as they should be.

The patterns are real lines, not pixels, so they print sharp and a click on one picks the wall. Drawings change only where a material already names a fill pattern.

![Brick, siding and shingles in an elevation](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/hatch-elevations/south.png)

*Brick, siding and shingles in an elevation*

## How it works

- `render/surfaces.rs` replaces `painted_fronts`. Whoever draws the picture, the processor or the graphics card, leaves with it the patterned faces it shows; the drawing over it lays each pattern in its face's own plane, cuts it to the face, and keeps the stretches whose pixels show that face.
- Painted component faces go the same way, so their patterns are lines too, and a view with one no longer falls back from the graphics card.
- Courses are measured from the project's zero on walls, so they run level round corners. On a roof they start at the eave.
- Per-view overrides of the projection pattern (another pattern, a colour, none) and halftone apply.
- Lines under a pixel apart at the view's scale are left out, as in plans. A view holds up to 50,000 lines: a pattern that would pass that is left out of every face it is on, never only some, and one note names it and counts them.
- Materials > Surface Pattern lists two kinds of pattern in one menu. It now says over each which views show it, since the ready-made ones draw in plans only.

No new command, field or file format.

## Not in this PR

- Curved walls, curtain walls, slab edges, wall ends, sweeps and fascias show no pattern.
- Moving, turning or aligning the pattern on a wall. The roadmap line now says so.
- A material's ready-made hatch (`brick`, `crosshatch`) still shows in plans only, so existing drawings don't change. To see brick on the sample house's elevations, set the Brick material's surface to the fill pattern `Brick 225 x 75`.
- `CLAUDE.md` stays at 2,996 words of its 3,000.

## Tests

`surface_pattern_tests.rs`: course heights and ends, what hides a pattern, openings, paint over a layer, foreshortening, joints shared by walls in line, roofs, overrides, halftone, picking, and that the picture underneath is untouched. A pattern past the budget is on no wall, and siding lines are one pixel row each, on screen and in a PNG. The graphics card test compares its pattern lines with the processor's.

At 2f19c455: 4,905 engine tests and 373 separate engine and CLI checks pass, the hostile-input sweep included; 3,111 window tests pass, and one (the section box caps on the card) fails only for want of a real graphics card here, as it does on main. Clippy 1.100 and `cargo i18n check` are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9me4LLseAj4NhdbJh
