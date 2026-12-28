<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

**Depends on #1220.** The diff here includes its commits until it merges.

## In short

The building code data has the heights of guards and handrails, and nothing reads them. A 20 in rail with 16 in gaps passes, and so does a mezzanine with no railing at all.

Each railing is now checked the way stairs and doors are, and says what to change. One window lists what no railing can say of itself: the edges people could fall from, and the stairs and ramps missing a guard or a handrail.

## Pictures

![The Check Guards window over a floor plan, listing the edges, the stair and the railing that fall short](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/stairs/rail-check-guards.png)

Check Guards on an upper floor. One edge is picked, and the plan lights it. The stretch where the stair comes up isn't listed.

## What changes

- Check Guards, on the Manage tab under Inquiry, lists what is missing or outside the rules. A click opens the plan there and lights the edge, clear of the window. It looks again when the model changes, and never for a turned view.
- Railings have a Building Code line, as stairs, ramps, doors and rooms do: the guard's height and openings, the handrail's height, grip, space from the wall, how far it runs on, and how it ends.
- The command under it, `guard_check`, lists the edges of floors and openings over a deep drop with nothing along them. The drop is looked for up to 36 in out from the edge, so a narrow ledge doesn't hide one. A wall high enough counts as a guard; a lower one is listed with its height. Roofs are looked at when asked.
- It also lists the stairs and ramps short of a guard on an open side, of a handrail on a side, or of handrails up the middle.
- A new Guards section in the building code data, and more rules in Handrails. The IBC's numbers were read in guides, not in the code book, so each is marked unchecked with its source, and a project can change any of them.
- A railing is checked by its type, not its pieces, so the check costs the same for a long one and a short one.
- File format 56. An older build doesn't know the new rules, so it says the file is newer. Older files take the rules from their code.

## Not in it

- A door or a window in the wall along an edge isn't looked at.
- Dwellings have lower limits in some places. A project sets those numbers itself.

## Checked

- New tests: each rule on a railing just inside and just outside it, the ready-made railings against the IBC, a mezzanine with an opening, a shaft, two floors side by side, and stairs and ramps short of something.
-
- The full CI passed on every Linux and Windows job at 6f59f66b, run in our fork, the core on Windows included: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52238365431). It doesn't show green because its macOS jobs never got a machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
