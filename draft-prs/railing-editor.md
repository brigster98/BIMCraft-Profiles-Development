<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1278.** The diff here includes its commits until it merges.

## In short

Today Edit Railing is a list of parts, one long column of settings and a small drawing with two tabs. You see either the side or the cut, never a stair, and you scroll to find a setting.

This change draws the railing being made across the top of the window, three ways at once: on a level floor, on a stair with its landing, and in section at a larger scale. Under the drawings the parts are listed by kind, and the picked part's settings stand in two columns, the common ones first and the rest folded under headings that say their value.

The payoff: every change shows at once where it matters (a handrail's run-on at the stair's foot, a baluster's spacing on a tread), and a click on a part in any drawing brings up its settings.

![A guard with a handrail: level floor, stair and landing, section](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/railing-editor/handrail-light.png)

![The same in the dark theme](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/railing-editor/handrail-dark.png)

![Pickets picked, the section in Detail](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/railing-editor/picket-detail-dark.png)

![A panel railing](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/railing-editor/panel-dark.png)

![On a 1280 by 720 screen: the drawings shrink, OK and Cancel stay in sight](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/railing-editor/small-screen-light.png)

## What changes

- The drawings come from the engine itself: `railings/sample.rs` builds the type being made on a sample stair of two flights and a landing, in a scratch model that holds the project's families and materials, so profiles and baluster families are drawn as they are.
- The drawings are kept (`railingtype/drawn.rs`) and made again only when the type being made or the project changes. A redraw, a hover or a pick builds nothing; a test counts it.
- A click on a part in any drawing picks it, as its row in the list does; the picked part is drawn in the accent.
- The level floor and the stair share one scale; the section has a larger one of its own, with the railing's height dimensioned.
- The section's label, Section · Full, opens a menu of two: Full, the whole height, and Detail, which leaves the longest plain stretch out at a break line so the rails show larger. Detail is offered only where a third of the height or more has nothing in it. The choice is the desktop's and is kept from one railing to the next.
- The parts are listed by kind (Rails, Posts, Balusters, Panel), each kind with its Add button, each row saying its size and place; Duplicate and Remove sit on the row.
- The picked part's settings stand in two columns: General, Shape, Position and the like at the left; at the right the rest, folded under headings that say their value (Purpose: Brackets off the posts; Past the Stair: Runs on).
- A usual post's start and end families are listed as posts of their own standing at the start and the end, as an added post is; the two separate pickers are gone. Saved, such a post goes back into the usual post's own start or end family, so a type opened and saved is the same type.
- The window is 1140 wide and as tall as the screen leaves; the drawings shrink first, so OK, Cancel and Apply stay in sight.

## Tests

`crates/ui-egui/src/tests/railing.rs`: the drawings are kept until the type being made changes; a click on a part in a drawing picks it; the section is Full until Detail is picked and the choice is kept; a start newel is listed as a post; the older tests of adding parts, handrails and spacing press the new buttons. `railingtype/drawn.rs`: the plain stretch, and a click picking the smallest shape under it. `railings/sample.rs`: a type tried on a stair with a landing.

Main has since taken in #1296, merged here at 347aeab9, with [a full run on it](https://github.com/brigster98/BIMCraft-Profiles-Development/actions?query=branch%3AIPedrax-Test%2Frailing-editor) going in our fork. The full CI passed on every Linux and Windows job before that merge, at 1bb7536e: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52559651969).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7stnT59njrMNWAhPt
