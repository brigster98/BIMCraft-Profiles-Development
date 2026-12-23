<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #PREVPR.** The diff here includes the commits under it until they merge.

## In short

Three windows framed side by side are one opening to the framer and the supplier, but they get three tags and three rows.

Now windows whose frames touch are read as one unit. One tag stands at the middle and says `(3) 3⁰5⁰`, or `9⁰5⁰` if you prefer the overall size, and a window schedule can have one row per unit. Nobody groups anything.

![One tag for joined windows](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/joined-windows/joined-windows.png)

## What it does

- Fields of every window: Unit Width, Unit Height, Unit Count, Unit Size, Unit Overall Size, Unit Mark, Unit Head Height, Unit Sill Height. A window alone is a unit of one.
- `whole_unit` on a window tag type (One Tag for Joined Windows). Tag All, tagging as you draw and Check Tags count a unit once, in plans and elevations.
- `by_unit` on a window schedule (One Row for Joined Windows). Count counts the unit once, Unit Count its windows, and a field that differs says `<varies>`.
- Two starter types, Window Size and Window Size, Overall. The default window tag stays as it was.
- The text value Window Unit joins neighbours up to 300 mm apart, or parts windows that touch.
- A unit is worked out from the wall's openings and never stored.

## Not in this PR

Windows by a door are in no unit yet, and the header over a unit is still framed window by window.

## Tests

Run on the top of the stack (the joined windows branch), which holds all of these slices:

- Engine: 4,951 passed, none failed, and 322 longer whole-program tests passed. The sweep of bad input over every command passed too.
- Desktop: 3,139 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Two small engine fixes and one window fix to material tags came after the full runs. The 52 engine tests of material tags, joined windows and wall layers and the 42 window tests of tags passed with them.
- This is the top of the stack, so those runs are its own.
- Clippy, formatting and the translation check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
