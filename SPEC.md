# SPEC: PUBZ (Native Desktop GUI HTML-to-EPUB3 Builder)

**Author:** Dr. Sohil Momin  
**Language:** Rust 2021  
**Mode:** **Native Desktop GUI** (`eframe`/`egui`)  
**Targets:** Windows 10/11 & Linux  
**Provenance:** Upgraded from [`IDEAS/PUBZ.md`](file:///G:/Users/Admin/Desktop/APPS/IDEAS/PUBZ.md).  
**Budgets:** Binary `< 5 MB` | Peak RAM `< 22 MB`

---

## 1. GUI Design & Workflows
Visual EPUB3 studio replacing the terminal wizard:
- **Metadata Form:** Book Title, Author (default `Dr. Sohil Momin`), Language (`en`), UUID (auto-generated).
- **Chapter List:** Drag-and-drop `.html` files or pick folder via `rfd`; natural alphanumeric sort (`ch2` before `ch10`) plus Up/Down reorder buttons.
- **1-Click Export:** Compiles spec-compliant EPUB3 (`mimetype` Stored first, `container.xml`, `content.opf`, `toc.ncx`, `nav.xhtml`, e-ink `style.css`, sanitized XHTML chapters) and reports output size & compile time in ms.

## 2. Cargo Configuration (`Cargo.toml`)
- **Dependencies:** `eframe = "0.29"`, `rfd = "0.15"`, `zip = { version = "2.1", default-features = false, features = ["deflate"] }`, `uuid = { version = "1.8", features = ["v4"] }`.
- **Release Profile:** `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.

## 3. Acceptance Criteria
- Output `.epub` passes EPUB3 `mimetype` and XHTML structure invariants.
- Unit tests verify natural sort, HTML-to-XHTML sanitization, and ZIP entry ordering.
