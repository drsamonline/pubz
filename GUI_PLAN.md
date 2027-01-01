# GUI_PLAN: PUBZ (`eframe` / `egui` HTML-to-EPUB3 Studio)

**Skill Applied:** `rust-gui-architect` (`egui` / `eframe` + `egui_extras`)

## 1. Threading & Zero-Clone Architecture
- **Worker Thread (`std::thread` + `std::sync::mpsc`):** HTML-to-XHTML sanitization and Deflate-9 EPUB3 ZIP compilation run in a background worker, reporting chapter progress and final byte size via `ctx.request_repaint()`.
- **Zero Per-Frame Clones:** Chapter list holds `PathBuf` + cached title `Arc<str>`; XML templates are built once during compile.
- **Error Surfacing:** Missing HTML files or write permission errors appear in an inline banner; zero `.unwrap()`.

## 2. Layout & Visual Polish
- **Top Menu Bar:** `File` (`Add HTML Files`, `Add Folder`, `Export EPUB...`), `Theme Toggle`.
- **Left `SidePanel` (`220px`):** Book Metadata Form (Title, Author, Language, UUID, Output Filename) + **Build EPUB3** primary button.
- **Central `CentralPanel`:** Drag-and-drop empty state or `egui_extras::TableBuilder` chapter list with **Natural Sort**, **Up/Down**, and **Remove** controls.
- **Bottom Status Bar:** Chapter count, build status, output size & compile ms.
- **Visuals & Tokens:** `rounding = 4.0`, padding `vec2(10.0, 6.0)`, spacing `4/8/16/24px`.
