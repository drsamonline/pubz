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

- Done on 2027-01-02: the 1 local `file:///G:/...` provenance links were removed from the docs.
- 7 `.unwrap()` calls in the source, 7 of them in `src/core/epub.rs`. Replace with handled errors so a bad file or a missing API cannot panic the app.
- Done 2027-01-02: CHANGELOG.md added.

## Improvements

- Done 2027-01-02: a screenshot of the Linux build sits on the landing page (`docs/assets/app-desktop.png`).
- Done 2027-01-02: the ubuntu CI job attaches `<repo>-linux-x64.tar.gz` to the release.
- Keep `SPEC.md` and the README in step when a feature changes.

## Release

- Tag `v0.1.0` with the notes from this audit.
