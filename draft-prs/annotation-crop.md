<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

When a plan is cropped, its notes, tags and dimensions are cut off at the same edge as the walls. A dimension string usually stands outside the building, so cropping to the building loses it.

This gives a view a second outline, for annotation only. It can be turned on or off, and each of its four sides can be set. The crop region still cuts the model, and what is written in the margin round it still shows.

Existing projects draw exactly as they did until someone changes the setting. A plan cropped for the first time starts with a margin of 25 mm (1") of paper, so its dimensions stay.

## What it adds

- **View > Annotation Crop**, a small button beside Crop View, for plans, sections, elevations and callouts.
- **A dashed outline with a round handle on each side**, outside the crop region's square ones. A drag shows the margin's size as it goes. The outline never prints.
- **Four margins in Properties**, 0 to 300 mm. They are measured on paper, so they hold when the view's scale changes.
- **Whole pieces**: a note, tag or dimension shows whole or not at all. In a plan's margins, a tag or dimension shows only when something it names is in the crop region.
- **A line in the status bar** when a note, tag or dimension is placed where the outline hides it.
- **Sheets**: the building never moves on the sheet when the margins change. The view's title moves down to clear whatever stands below. An exported view grows to take its margins in.
- The command `annotation_crop`, and `annotation` on `crop`.

Turned off, the crop region leaves annotation alone and all of it shows. Sections and elevations drew that way already, so they start off.

To make room for the button at 1280 px, Thin Lines and Dark Mode now stand one over the other on the View tab.

## Screenshots

The same cropped plan before and after:

![A cropped plan without its dimension and note, and the same plan with them](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/annotation-crop/pr-before-after.png)

The outline and its handles round a cropped plan:

![A cropped plan with a dashed outline and round handles outside its crop region](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/annotation-crop/pr-window.png)

A plan and a section on a sheet, their titles clear of the notes:

![A sheet with a cropped plan and section, notes and dimensions in their margins](https://raw.githubusercontent.com/brigster98/BIMCraft-Profiles-Development/pr-assets/annotation-crop/pr-sheet.png)

## Tests

New: 13 engine tests in `annotation_crop_tests.rs` and 9 window tests in `tests/annotation_crop.rs`, with new payloads in the hostile-input sweep. One existing test changed: `plan_view_tests.rs` now crops with `"annotation": 0`, since a first crop keeps a margin.

On this commit:

- Engine: 4,903 passed, the hostile-input sweep included, and 322 in `crates/core/tests`. The CLI's 51 pass.
- Desktop: 3,118 passed. One failed, `the_card_draws_a_section_box_s_caps…`, which needs a real graphics card and can't run on the machine used.
- Clippy (1.100, `-D warnings`), formatting and `cargo i18n check` are clean.
- Tried by hand with a real mouse in the running app.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF6Mqjyqahu98nPdCpG
