# PLAN — pubz

Audit run on 2027-01-02 against the repository at that date.

## State

| Check | Result |
|---|---|
| Version | 0.1.0 |
| Licence | MIT |
| CI (cargo check + cargo test) | passing |
| Unit tests | 3 |
| Source | 6 files, 833 lines |
| README card, badges, support block | yes |

## Fixes

- Drop the local `file:///G:/...` provenance links in the docs (1 of them). They point at a folder that only exists on the build machine.
- 7 `.unwrap()` calls in the source, 7 of them in `src/core/epub.rs`. Replace with handled errors so a bad file or a missing API cannot panic the app.
- No CHANGELOG.md yet.

## Improvements

- Add a real window screenshot beside the drawn README card.
- Publish a release binary from CI as a workflow artifact.
- Keep `SPEC.md` and the README in step when a feature changes.

## Release

- Tag `v0.1.0` with the notes from this audit.
