<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

Head height is the number people set openings by: "all heads at 8'-0"". Today a window reports its sill and its height, and you add the two up yourself. If the wall starts below the floor, that sum is wrong too.

Now every door and window reports its Head Height. It sits under Sill Height in Properties, and you can type it there and the sill follows. Door and window schedules can list it, and a tag can show it.

## What it does

- **Measured from the level.** Head Height is the wall's base offset, plus the sill, plus the opening's height. Sill Height is still measured from the wall's base, so nothing that exists changes. The two can therefore start from different places: in a wall whose base is 300 below its floor, a window with Sill 1200 and Height 1200 has its head at 2100 over the floor, not 2400.
- **Worked out, never stored.** There is no new data in the file and no `FORMAT` change. `elements` gives it as `head_height`.
- **Settable.** `modify {id | ids, head_height}` moves each opening's sill until its head is there. With several selected, each uses its own height. With a new `type` in the same call, the new type's height counts. Giving `sill` and `head_height` together is refused, and so is a head so low that the sill would drop under the wall's base.
- **Existing projects keep what they have.** A project parameter, a family parameter or a schedule's calculated field already called Head Height stays as it is and is what the field reads. No new project parameter of that name can be made for doors or windows, by `parameter` or by `parameter_import`, since they now have one.

## Where

- `commands.rs`: `head_height` in a door's and a window's JSON, and `heads_at` for `modify`.
- `schedule.rs`: the field, which tags read too.
- `properties.rs`, and the same row in Rune's table.
- A paragraph in `docs/areas/schedules.md`, and the catalogs.

![Head Height under Sill Height in Properties](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/head-height/properties.png)

## Tests

New tests:

- Core: a window and a door report their head over the level, with the wall's base at it and 300 below; a schedule and a tag read it; setting it moves the sill, for one, for several and with a new type, and undoes in one step; what is refused leaves the model as it was; a project parameter, a calculated field and a family parameter of the name stay what is read; no new project parameter takes the name.
- Desktop: the row stands between Sill Height and Width for a window and a door, takes a typed height in millimetres and in feet and inches (8' gives 8'-0"), and Undo puts the sill back.

Run locally: the core tests around schedules, tags, labels and parameters, the new desktop test, clippy with Rust 1.100, `cargo fmt --check` and the `i18n` check all pass. Full suites, run locally:

- Desktop: 3,110 passed, 1 failed. The failure is `gpu::tests::the_card_draws_a_section_box_s_caps_as_the_processor_does_and_drops_them_when_asked`, which fails on this machine's software renderer without this change too.
- Core (library tests): 4,893 passed, none failed, all but `hostile_params_never_panic_or_break_the_model`, which takes hours on this machine; CI runs it.

## Not in this PR

Window head heights in elevations' level markers, and schedules reading door and window families' own parameters. The second is a separate change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF9Vn58ECyUjqhppNP4
