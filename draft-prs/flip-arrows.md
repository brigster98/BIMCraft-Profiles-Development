<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

The status bar and the docs speak of flip controls on the plan, but none are drawn. A swinging door turns over with Space or from Properties; a window can only turn its face, a sliding door turns neither way, and neither does a cabinet.

With this PR a selected window or door shows two small arrows on the plan: one flips it left/right, the other inside/outside. One click is one flip and one Undo. Arrows are never printed.

The person who makes a family decides which arrows it has and where they sit, with a new Flip Arrow tool in the Family Editor. So a vanity or a sink base can be handed too, and a fixed window, the same left and right, can leave that arrow off.

**Draft: the engine and window suites pass, the hostile-parameter sweep included.**

It also carries #1122's one commit, so the checks can run.

![A sliding window selected on the plan with its two flip arrows, and a sink base with its own](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/flip-arrows/plan-light.png)

![The Family Editor: Flip Arrow on the Annotate tab, its two ways, and the arrow a new window comes with](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/flip-arrows/family-editor-light.png)

## How it works

- A family's plan symbols may be flip arrows: `flip: {way: "hand" | "facing", at: [x, y]}`, one a way, with numbers or formulas for its place and `visible` to leave it off for some types. A project never draws one, so no plan, sheet, PDF, DXF or IFC has it.
- The ways a family turns are the ways of its arrows. A door's or a window's family with none turns both ways, so every older window family can now be turned left/right too, as it is, and every sliding, folding or fixed door both ways. `flip_arrows: false` in its options says it turns neither, which the editor sets when the last arrow is deleted.
- A family that loses an arrow doesn't break a project: what is flipped stays so, and can still be turned back.
- `flip` takes components. Theirs uses the fields they have (`mirrored` and `angle`), about the insertion point, which stays where it is. One on a wall's face turns left/right alone, as front to back would put it through the wall.
- The arrows show for one unpinned element selected with Modify, keep their size on the screen, move apart where they would run together, and go when the element is too small on the screen to hold them. A drag begun on one does nothing. Each stands on the line it turns the family about, so it stays under the pointer and a second click undoes the first.
- Space goes on as before and does more: a window turns its face, then left/right too; a sliding or folding door steps as a swinging one does; a component keeps its quarter turn. While a window is placed Space steps the same way.
- Family Editor: Annotate > Control > Flip Arrow, then a click in the plan. It keeps to the line it turns the family about, drawn dashed. A click on a placed arrow selects it and a drag moves it, its formula kept. The first arrow in an older door or window family brings the other way's with it, so no flip is lost unsaid.
- The starter doors and windows have their arrows, and New Family starts a door, a window, a cabinet, a fixture and a piece of furniture with theirs.
- The file format stays 22, which no release has yet, with a note by `FORMAT`.

## Speed

The arrows are worked out for the one element selected and drawn over the kept plan picture. Selecting redraws no plan, and the 3D view has nothing new to draw.

## Not in this PR

- Arrows in elevations, sections and the 3D view, and on walls and stairs, which keep Space and the Flip button.
- A button in the Family Editor that shows the family flipped.
- The Rune front end, which isn't shipped: its family Properties name an arrow as a symbolic line.

## Tests

- New: 5 engine tests (`flip_tests.rs`) and 10 in the window (`tests/flip_arrows.rs`). A plan's SVG, DXF, PDF and PNG are byte for byte the same with and without arrows.
- Engine: 4,894 pass, the hostile-parameter sweep among them, and 322 in the separate test files. One older test failed in that run: it said every starter symbol is in the Opening subcategory, and a flip arrow, never drawn, is in none. It is corrected; its new check was run by itself and passes.
- Window: 3,119 pass. One graphics card test (a section box's caps) fails on the software driver of the machine used, on main too.
- Clippy 1.101, formatting and translation catalogs are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7c9kD9unyVXn3XbBs
