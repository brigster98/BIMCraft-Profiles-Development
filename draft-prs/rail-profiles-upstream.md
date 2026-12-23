<!-- claude-projects-attribution: {"github_login":"brigster98"} -->
## In short

Today a railing's rails can only be a rectangle or a circle. A real handrail has a shape: a rounded crown, finger grooves,
a shoe rail under the balusters.

This PR lets a rail take its shape from a profile family, the same families wall sweeps already use (#910) and mullions use
in #940. You pick a profile in Edit Railing, and the rail sweeps that outline up the stair, round the landings and bends.

The payoff: one profile drawn once shapes every rail of that kind, and changing the profile changes them all.

## What changes

- `RailPart.profile: Option<RailProfile>` (`{family, type}`), the rail's Profile. Without it a rail is the rectangle or
  circle it always was.
- Placement: the profile's origin sits at the rail's `height` on the rail's line (plus its `offset`), its x
  across the railing to the left of its line, its y up. Rail profiles are usually drawn hanging from their origin,
  so their top lands on the height (a 2" circle on a 3'-0" rail has its top at 3'-0"). A profile
  drawn below or above its origin hangs below or stands above the height, and the railing type's `height` is then the
  top of its highest rail as placed.
- The outline's box is the rail's width and depth (`railings::profiled`), so balusters and panels that go up to the rail
  meet its underside, and so the plan, picking and IFC (boxes along the rail, as every rail is today) need no changes.
- A flipped railing mirrors the profile. Holes in a profile are left out, because a rail is closed.
- `path::sweep` closes the ends of a section that isn't convex by ear clipping (`geom::triangulate`) instead of a fan from
  its middle, which folded back over a notch. Convex sections keep the fan, so rectangles and circles mesh as before.
- Checked in `railings::check_type`: the family must be the project's, a profile family, and have that type, or the
  type is refused, saying which types there are. A family rename and a type rename follow into the rail, Purge keeps
  the family, and `delete_type` refuses a type a rail names.
- Desktop: a rail's Shape in Edit Railing is one list: Rectangle and Circle as before, then each profile family's
  `Family : Type`. With a profile picked, Width and Height of the bar are hidden, the height row reads Height of its origin,
  and the profile is drawn large beside the preview with a cross at its origin.
- `railings::built_height` is a railing's height as built (a profiled rail's top as its profile places it), read by
  the `type` command, `elements`, IFC and Edit Railing, so it follows an edit of the profile family.
- What is kept: a profile's outline is worked out once and kept until the families change, and the 3D scene holds the swept
  rails, so turning the camera or editing something else makes none again.
- FORMAT stays 22 (unreleased). A note in `model.rs` says what an older build does with the field.

## Tests

- `railing_profile_tests.rs`: the outline swept to its real volume, with its origin at the rail's height and its ends facing
  out (an L-shaped profile, not convex); balusters meet the profile's underside, also for profiles drawn below and above
  their origin; a section whose ears don't cover it closes its ends by the fan; a family edit that would break a rail is
  refused; a flipped railing mirrors it; an offset
  moves the origin; refusals; rename, rename_type, Purge and delete_type; a file round trip; hostile input.
- `ui-egui` `tests/railing.rs`: Edit Railing picks a profile from the Shape list and puts it on the type.
- Pictures: `BIMCRAFT_RAILING_SHOTS=dir cargo test -p bimcraft-core railing_profile_shots` (3D, section, plan), and
  `BIMCRAFT_RAILING_DUMP=dir` for Edit Railing in light and dark.

## Left for later

- IFC writes a profiled rail as boxes along it, as it writes every rail today. An `IfcExtrudedAreaSolid` or
  `IfcSweptDiskSolid` per stretch is its own change.
- Posts and balusters shaped by families (turned balusters, newels) are the next step.

## Pictures

![A rail shaped by a profile family](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/rails/rail-3d.png)

A railing whose top rail is a profile family.

![The rail in section](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/rails/rail-section.png)

The profile hangs from the rail's Height at its origin.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8Rezm887EMpBPv7Qs
