<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

Depends on #1031.

## In short

#1031 gives a new project a starter profile, Fascia Board. Put it on a wall as a wall sweep, export to IFC and open that IFC in BIMCraft: the file was refused, with "`Fascia Board` isn't a profile family".

After this PR the file opens. The sweep comes back as solids in a family beside the profile, named Fascia Board (2), and the profile stays a profile.

The payoff: every IFC BIMCraft writes with a starter profile on a wall can be opened again.

## The cause

A wall sweep comes back from IFC as solids in a family named after its profile. A new project now has a profile by that name, which its fascia types are made of, and the family of solids was put in its place.

## What it changes

`import.rs`: families read from the file take no name of a profile the project has. They are numbered on, as a family of another class of the same name already was.

## Tests

- `ifc_sweep_tests::a_sweep_of_a_starter_profile_comes_back_beside_the_profile`: exported and opened, the profile is still a profile, the sweep is there beside it, and the project passes its check. The same steps are refused on #1031 without it.

339 core tests on IFC export and import pass with it. `cargo fmt --check` passes. **Still running:** the full test suites of the core and the desktop, on this branch.

It also carries #1122's one commit, so the checks can run.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF68dWHg6HDRHjkH64J
