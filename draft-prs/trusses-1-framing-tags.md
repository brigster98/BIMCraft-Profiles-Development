<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
## In short

Today BimCraft works out the joists, rafters and studs of a framed floor, roof or wall, but a plan can't say what they are. A framing plan an architect issues labels each field of joists ("2x10 JOISTS @ 16" O.C.") and tags single members, so the engineer and the framer read the same drawing.

This PR adds both. A framing callout is a line drawn across the members, and its lettering says what it crosses. A framing tag is fixed to one member. Both are worked out from the model, so they change when the framing changes. Members can also carry marks, and framing lines are split by kind so each kind can be styled.

It also carries one separate fix that is worth reviewing on its own: when a floor was rotated or mirrored, upstream kept its `framing_angle`, so its joists kept running the old way. They now turn with the floor (commit a0306a65).

First of a stack of five PRs: two for framing plans (this one and #968, species, grade and headers), then three roof improvements (#969 Rafter Cut, #970 Plate Offset From Base, #971 Rafter or Truss and roofs that follow their walls). Review this one first; it depends on no open PR. Up to date with main at `77029ecb`.

## What it adds

- **Framing callout** (`tag` with `span`): a line square to the members of a framed floor, roof or wall, lettered with the member it crosses and the framing type's spacing. The text is worked out each time and never stored. `span: true` lays it across the whole field, and `slope` picks a roof's slope. It follows its host through move, rotate, mirror, scale and copy. A line that crosses no member reads "?".
- **Framing tag** (`tag` with `member`): it holds a member's lasting key, reads its section and follows it. It takes `attach` (start, middle or end), and a tag's `orientation` like any other: `model` lies along the member. A callout lies on its line and refuses `orientation`.
- **Tag many**: `tag {category: framing, roles?, ids?}` tags every member that isn't tagged in the plan yet (at most 4,096 at once).
- **Marks**: `framing_member` takes a mark on any framed host. Floors and roofs keep mark-only edits in `framing_edits`, and `Model::check` refuses a size there. A Mark tag reads the mark. The same mark on members of another size is warned about, not refused.
- **Framing lines by kind**: Floors > Framing Lines and Roofs > Framing Lines get rows by kind (joists or rafters, beams and headers, blocking).
- Framing types gain `size`, the name a plan calls a member by.
- In an imperial project, dressed lumber reads by its usual name where its framing type gives no size: 1 1/2" x 5 1/2" reads `2x6`.
- Desktop: Annotate > Tag > Framing Callout and Framing Tag. Between its two clicks a callout shows its line and what it will read. A framing tag outlines the member under the cursor, with what it will read. Framing a type that has no structure layer says which box to tick in Edit Type.
- Fixes found along the way: a callout reads the field's own size rather than a deeper hip rafter's; a callout across a hipped slope stays on the roof; a callout's line ends where its span does at any zoom.

Format 22 notes are added for floor and roof `framing_edits` and for a tag's `attach`. No `FORMAT` bump, since 22 is unreleased.

## Tests

Callouts through each motion on a floor and a roof, a tag's station key after a new spacing, marks and the duplicate-mark warning, tag many, the floor's joists turning with rotate and mirror, and the desktop menu items (egui_kittest). The full core suite passed on 215e4164, and the desktop suite on f64faa04. The only desktop failures were the 7 tests that need a graphics card, which fail on main too in a box without one.

## Pictures

![Framing callouts on joists, with the beam tag](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/roofs/framing-callouts.png)

A floor's joists with their span callouts (size, species and grade, spacing) and a tagged beam, on a made-up house.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8zfbu1qapduRA8Wed
