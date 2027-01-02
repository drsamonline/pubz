# pubz

<!-- visual:start -->
<p align="center">
  <img src="assets/readme/card.svg" alt="pubz: HTML to EPUB3 compiler and chapter builder with a native GUI" width="100%">
</p>
<!-- visual:end -->

Native GUI HTML-to-EPUB3 compiler and chapter builder.

[![licence](https://img.shields.io/badge/licence-MIT-blue)](LICENSE) [![rust](https://img.shields.io/badge/rust-2021-orange)](Cargo.toml) [![platform](https://img.shields.io/badge/platform-windows%2010%20%2F%2011%20%C2%B7%20linux-lightgrey)](#build) [![mode](https://img.shields.io/badge/mode-native%20GUI-informational)](#what-it-does)

**Page:** https://drsamonline.github.io/pubz/

## What it does

Visual EPUB3 studio replacing the terminal wizard:
- **Metadata Form:** Book Title, Author (default `Dr. Sohil Momin`), Language (`en`), UUID (auto-generated).
- **Chapter List:** Drag-and-drop `.html` files or pick folder via `rfd`; natural alphanumeric sort (`ch2` before `ch10`) plus Up/Down reorder buttons.
- **1-Click Export:** Compiles spec-compliant EPUB3 (`mimetype` Stored first, `container.xml`, `content.opf`, `toc.ncx`, `nav.xhtml`, e-ink `style.css`, sanitized XHTML chapters) and reports output size & compile time in ms.

## Build

```
cargo build --release
cargo test
```

Release profile: `opt-level = "z"`, LTO, one codegen unit, `panic = "abort"`, stripped. Budgets: Binary `< 5 MB` | Peak RAM `< 22 MB`.

**Linux:** the same source builds on Ubuntu — CI runs check, test and a release build on `ubuntu-latest`, and the release carries a `pubz-linux-x64.tar.gz`.

**Tests:** 3 passed — `cargo test`, run in CI on Windows and Linux.

## Docs

| File | Contents |
|---|---|
| [`SPEC.md`](SPEC.md) | Specification and acceptance criteria |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | Module layout |
| [`GUI_PLAN.md`](GUI_PLAN.md) | Window and screen plan |
| [`ROADMAP.md`](ROADMAP.md) | Phases |
| [`TASKS.md`](TASKS.md) | Task checklist |

## Licence

MIT. © 2026 Dr Sohil Momin.

---

## Support

**Sponsor:** [GitHub Sponsors](https://github.com/sponsors/drsamonline) · [Ko-fi](https://ko-fi.com/matneo) · [PayPal](https://paypal.me/drsohilmomin?locale.x=en_GB&country.x=IN) · [books](https://www.amazon.com/stores/author/B08ZT331LY/allbooks) · UPI `drsohilboi@ybl` — free, offline, no account

Nothing is gated behind it: no accounts, no tracking.
