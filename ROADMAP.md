# ROADMAP: PUBZ

## Phase 1: Core EPUB3 Compiler
- Implement `core/sort.rs`, `core/xhtml.rs`, and `core/epub.rs`.

## Phase 2: Native EPUB Studio GUI
- Implement `ui.rs` (`eframe` + `rfd`) with metadata form, chapter reordering, and export.

## Phase 3: Verification & Release
- Unit test natural sort and ZIP `mimetype` header; build `--release` (`< 5 MB`).
