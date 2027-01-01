# ARCHITECTURE: PUBZ

## 1. Module Layout
```
src/
├── main.rs        # eframe::run_native entry point
├── ui.rs          # Metadata form, chapter reorder list, drag-and-drop, rfd export
└── core/
    ├── sort.rs    # Natural alphanumeric sorter
    ├── xhtml.rs   # HTML -> valid EPUB3 XHTML sanitizer & <title> extractor
    └── epub.rs    # In-memory ZIP assembly (mimetype Stored first, OPF, NCX, NAV, CSS)
```
