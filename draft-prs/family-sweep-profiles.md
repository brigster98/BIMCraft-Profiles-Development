<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

A sweep in the Family Editor pushes a shape along a path: a casing round a window, a moulding round a cabinet. Today that shape has to be drawn by hand each time, even when the project already has it as a profile family that wall sweeps use.

With this PR the sweep can take its shape from a profile family instead. You pick it from a list beside Edit Profile, see its outline on the path, and finish.

One moulding, drawn once, now serves walls and families alike, and its size can follow the family's own parameters.

## What it does

- **Select Profile** lists the drawn profile, the profiles already in the family, and the project's. A project profile is copied into the family at Finish; Cancel leaves nothing behind. Long lists have a filter.
- **Load Profile** reads a profile family from a file and picks it.
- **Flip** turns it over. Properties sets the offsets, the angle and the profile's own sizes, each of which can be tied to a family parameter with "=".
- A finished sweep changes its profile, type and sizes in Properties.
- **Edit Profile** opens the family's own copy, never the project's. If the two differ, Properties says so, and taking the project's asks first and says how many sweeps change with it.
- Works for solid and void sweeps. A profile that can't be made is refused with the reason, and the last pick stays.

No file format change: the engine could already store this (`sweep.family`), and only the window lacked it.

## Screenshots

The list beside Edit Profile:

![The profile list open on the ribbon](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-sweep-profiles/1-list-rev-light.png)

A profile picked, its outline on the path, dark theme:

![The picked profile's outline and its Profile group](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-sweep-profiles/2-picked-bimcraft-dark.png)

The finished sweep, its profile still editable in Properties:

![The finished sweep selected](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/family-sweep-profiles/3-made-rev-light.png)

## Left out

Swept blends still use drawn profiles.

## Tests

15 new window tests in `tests/family_sweep_profile.rs`. On this tip the whole desktop suite passes (3,125 tests) but for `the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software graphics driver without these changes too. The core's unit tests (4,889), its integration tests and the hostile-parameter sweep (all four parts) pass. Format, clippy (1.100.1) and the catalog check are clean.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6CCoPUJpGk8moqu8t
