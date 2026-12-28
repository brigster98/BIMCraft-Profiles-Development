<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Draft: it works and the window's tests pass; the full test run is still going, and it has not been tried by hand yet._

## In short

The box in the corner of the views that says "Note" or "Error" stays until someone clicks its X or another message takes its place. Press Tab over a line and "Chain: 4 lines — Tab: select the chain, Shift+Tab: previous" is still there minutes later, long after the chain is gone. An error such as "Pictures go in floor plans…: open one, then paste." sits over the drawing the same way.

This lets a message leave once it has been read. Tab's chain note goes with its chain. Any other note or error leaves after a few seconds of work, and waits while the pointer is on it. A save that failed still stays until it is dismissed.

The payoff is a corner of the drawing that is clear again without a click, and a message that is never lost while nobody is at the machine.

## What changes

- **Tab's chain note goes with the chain**: when the pointer leaves it, on Escape, and on the click that takes it, in plans, sections, 3D views and sketches. While the chain is lit the note stays, since its keys still work. A message that came since is left alone.
- **A note or an error leaves by itself**: four seconds for a note, six for an error, plus a twentieth of a second for each character, twenty seconds at most.
- **Only time at work counts.** The count runs while the pointer moves or keys are pressed, and for two seconds after. A message that came up with nobody there is still there when they are back. A frame that hung counts as a tenth of a second.
- **It waits under the pointer**, so it can be read, copied, or its folder link clicked, and has a second and a half more once the pointer is off it.
- **A save that failed stays until dismissed**: the project's, a central model's, and the recovery copy's. Another place marks its message the same way with `BimApp::status_stays`.
- Copy and Dismiss work as before.

## How it is made

`status::NoteClock` (`crates/ui-egui/src/status.rs`) holds the count and is tested on its own. `BimApp::warning` asks it each frame the box is drawn and asks for another frame a tenth of a second on only while the count runs, so an idle window stays idle. No command, file or core change.

## Tests

In `tests/chain.rs` and `status.rs`: the chain note goes with the chain and stays while it is lit; another message stays when the chain goes; an error and a note leave while the work goes on; a message waits with nobody there and under the pointer; a failed save stays; the clock's times, the long frame, a new message starting again.

`cargo fmt --check` and Clippy on `bimcraft-ui-egui` pass. The crate's suite at 9fc8b6faf on Linux: 3,957 pass; the 12 that fail need a graphics adapter the machine lacks ("No adapter found"), the same 12 as on main. The core and the other crates are untouched and were not run.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF7LxBbJqyVRdJLPFHD
