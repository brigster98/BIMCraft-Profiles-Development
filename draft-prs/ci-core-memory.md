<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

## In short

The Linux checks often die partway with "the runner has received a shutdown signal" or a lost connection, and no test is named. The likely cause is memory: the build asks for more than the machine has.

After this PR the two biggest pieces are built one after the other instead of side by side, so each fits.

## What was measured

With `ci/fast-build.toml` on a 4-core Linux machine:

| Build | Peak memory |
|---|---|
| The core's unit tests, 2 jobs | 13.2 GB |
| The core's unit tests, 4 jobs | over 13.9 GB (stopped by that machine's 14.3 GB limit) |
| The core itself | 7 to 8 GB |
| Everything except the core's tests, 4 jobs | 12.3 GB |

One `cargo test` builds the first and third together, about 21 GB, and the runner has 16. Fewer jobs or `lto = "off"` don't lower the unit tests' own peak much.

## What it changes

- Core without LAZ: `--lib` first, then `--test '*'`.
- Test (Linux): the core's unit tests, then everything else, then the core's integration and doc tests. The same tests run, with the same skips. Windows and macOS are unchanged.

## Limits

13 to 14 GB on a 16 GB machine is a thin margin that shrinks as the core grows. The lasting cure is to split the core's unit tests into smaller crates. The Linux job may take a few minutes longer, since the core can be built once more.

## Tests

`actionlint` passes. The two heaviest builds (the core's unit tests, and everything else) were run by themselves and finished. The integration and doc test steps were not run separately. Whether GitHub keeps its machine shows only on this PR's own run.
