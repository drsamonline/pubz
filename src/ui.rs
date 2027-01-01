use crate::core::epub::{build_epub, new_uuid, BookMeta, ChapterInput};
use crate::core::sort::natural_cmp;
use crate::core::xhtml::extract_title_or_fallback;
use eframe::egui;
use egui_extras::{Column, TableBuilder};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Instant;

const CARD_DARK: egui::Color32 = egui::Color32::from_rgb(22, 27, 34);
const BORDER_DARK: egui::Color32 = egui::Color32::from_rgb(48, 54, 61);
const ACCENT_INDIGO: egui::Color32 = egui::Color32::from_rgb(0, 120, 212);
const ACCENT_CYAN: egui::Color32 = egui::Color32::from_rgb(0, 183, 195);
const EMERALD: egui::Color32 = egui::Color32::from_rgb(16, 185, 129);
const ROSE: egui::Color32 = egui::Color32::from_rgb(232, 17, 35);
const AMBER: egui::Color32 = egui::Color32::from_rgb(255, 185, 0);

enum WorkerMsg {
    Built { bytes: u64, out: PathBuf, ms: u128 },
    Error(String),
}

pub struct PubzApp {
    dark_mode: bool,
    visuals_applied: Option<bool>,
    meta: BookMeta,
    chapters: Vec<ChapterInput>,
    rx: Option<Receiver<WorkerMsg>>,
    last_size_kb: String,
    last_ms: String,
    status_msg: String,
    is_error: bool,
}

impl Default for PubzApp {
    fn default() -> Self {
        Self {
            dark_mode: true,
            visuals_applied: None,
            meta: BookMeta {
                title: "Untitled Book".to_string(),
                author: "Dr. Sohil Momin".to_string(),
                language: "en".to_string(),
                book_uuid: new_uuid(),
            },
            chapters: Vec::new(),
            rx: None,
            last_size_kb: "â€”".to_string(),
            last_ms: "â€”".to_string(),
            status_msg: "Drop .html chapters or click + Add HTML".to_string(),
            is_error: false,
        }
    }
}

impl PubzApp {
    fn apply_theme(&mut self, ctx: &egui::Context) {
        if self.visuals_applied == Some(self.dark_mode) {
            return;
        }
        let mut visuals = if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        let sq = egui::Rounding::same(2.0);
        visuals.window_rounding = sq;
        visuals.widgets.noninteractive.rounding = sq;
        visuals.widgets.inactive.rounding = sq;
        visuals.widgets.hovered.rounding = sq;
        visuals.widgets.active.rounding = sq;
        visuals.widgets.open.rounding = sq;
        if self.dark_mode {
            visuals.panel_fill = egui::Color32::from_rgb(13, 17, 23);
            visuals.extreme_bg_color = egui::Color32::from_rgb(8, 11, 16);
            visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(22, 27, 34);
            visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(48, 54, 61));
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(31, 41, 55);
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(55, 65, 81));
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0, 120, 212);
            visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(56, 189, 248));
            visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0, 90, 158);
            visuals.selection.bg_fill = egui::Color32::from_rgb(0, 120, 212);
        } else {
            visuals.panel_fill = egui::Color32::from_rgb(243, 243, 243);
            visuals.extreme_bg_color = egui::Color32::WHITE;
            visuals.widgets.noninteractive.bg_fill = egui::Color32::WHITE;
            visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(209, 213, 219));
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(229, 231, 235);
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(209, 213, 219));
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0, 120, 212);
            visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
            visuals.selection.bg_fill = egui::Color32::from_rgb(0, 120, 212);
        }
        ctx.set_visuals(visuals);
        let mut style = (*ctx.style()).clone();
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.window_margin = egui::Margin::same(12.0);
        style.spacing.indent = 16.0;
        ctx.set_style(style);
        self.visuals_applied = Some(self.dark_mode);
    }

    fn add_paths(&mut self, paths: Vec<PathBuf>) {
        let mut added = 0usize;
        for p in paths {
            if p.is_dir() {
                if let Ok(entries) = fs::read_dir(&p) {
                    for e in entries.flatten() {
                        let ep = e.path();
                        if is_html(&ep) && !self.chapters.iter().any(|c| c.path == ep) {
                            let title = guess_title(&ep, self.chapters.len() + 1);
                            self.chapters.push(ChapterInput { path: ep, title });
                            added += 1;
                        }
                    }
                }
            } else if is_html(&p) && !self.chapters.iter().any(|c| c.path == p) {
                let title = guess_title(&p, self.chapters.len() + 1);
                self.chapters.push(ChapterInput { path: p, title });
                added += 1;
            }
        }
        if added > 0 {
            self.chapters.sort_by(|a, b| {
                natural_cmp(
                    &a.path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
                    &b.path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
                )
            });
            self.status_msg = format!("Added {added} HTML chapter(s) (natural sorted)");
            self.is_error = false;
        }
    }

    fn export_epub(&mut self, out: PathBuf, ctx: &egui::Context) {
        let meta = self.meta.clone();
        let chapters = self.chapters.clone();
        let (tx, rx) = mpsc::channel();
        let ctx_clone = ctx.clone();
        self.rx = Some(rx);
        self.status_msg = "Compiling EPUB3...".to_string();
        self.is_error = false;

        thread::spawn(move || {
            let start = Instant::now();
            match build_epub(&meta, &chapters, &out) {
                Ok(bytes) => {
                    let _ = tx.send(WorkerMsg::Built {
                        bytes,
                        out,
                        ms: start.elapsed().as_millis(),
                    });
                }
                Err(e) => {
                    let _ = tx.send(WorkerMsg::Error(e));
                }
            }
            ctx_clone.request_repaint();
        });
    }

    fn poll_worker(&mut self) {
        let Some(rx) = &self.rx else { return };
        if let Ok(msg) = rx.try_recv() {
            match msg {
                WorkerMsg::Built { bytes, out, ms } => {
                    self.last_size_kb = format!("{:.1} KB", bytes as f64 / 1024.0);
                    self.last_ms = format!("{ms} ms");
                    self.status_msg = format!("Compiled EPUB3 ({bytes} B) in {ms} ms -> {}", out.display());
                    self.is_error = false;
                }
                WorkerMsg::Error(e) => {
                    self.status_msg = e;
                    self.is_error = true;
                }
            }
            self.rx = None;
        }
    }
}

fn is_html(p: &PathBuf) -> bool {
    p.is_file()
        && matches!(
            p.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase()).as_deref(),
            Some("html" | "htm" | "xhtml")
        )
}

fn guess_title(p: &PathBuf, idx: usize) -> String {
    let fallback = p
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("Chapter {idx}"));
    fs::read_to_string(p)
        .map(|raw| extract_title_or_fallback(&raw, &fallback))
        .unwrap_or(fallback)
}

fn accent_button(ui: &mut egui::Ui, enabled: bool, label: &str, fill: egui::Color32) -> egui::Response {
    let btn = egui::Button::new(egui::RichText::new(label).strong().color(egui::Color32::WHITE))
        .fill(if enabled { fill } else { egui::Color32::from_rgb(55, 65, 81) })
        .rounding(6.0);
    ui.add_enabled(enabled, btn)
}

fn stat_card(ui: &mut egui::Ui, title: &str, value: &str, accent: egui::Color32, dark: bool) {
    let bg = if dark { CARD_DARK } else { egui::Color32::from_rgb(241, 245, 249) };
    let border = if dark { BORDER_DARK } else { egui::Color32::from_rgb(203, 213, 225) };
    egui::Frame::none()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0_f32, border))
        .rounding(8.0)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(4.0, 28.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, 2.0, accent);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(title).small().color(egui::Color32::from_rgb(148, 163, 184)));
                    ui.label(egui::RichText::new(value).strong().size(14.0));
                });
            });
        });
}

impl eframe::App for PubzApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);
        self.poll_worker();

        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if !dropped.is_empty() {
            self.add_paths(dropped);
        }

        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.label(egui::RichText::new("PUBZ").strong().color(ACCENT_INDIGO));
                ui.separator();
                ui.menu_button("File", |ui| {
                    if ui.button("Add HTML Files...").clicked() {
                        if let Some(files) = rfd::FileDialog::new().add_filter("HTML", &["html", "htm", "xhtml"]).pick_files() {
                            self.add_paths(files);
                        }
                        ui.close_menu();
                    }
                    if ui.button("Add Folder...").clicked() {
                        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                            self.add_paths(vec![dir]);
                        }
                        ui.close_menu();
                    }
                    if ui.button("Clear Chapters").clicked() {
                        self.chapters.clear();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(if self.dark_mode { "â˜€ Light" } else { "ðŸŒ™ Dark" }).clicked() {
                        self.dark_mode = !self.dark_mode;
                    }
                });
            });
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.colored_label(if self.is_error { ROSE } else { EMERALD }, "â—");
                ui.label(&self.status_msg);
            });
        });

        egui::SidePanel::left("pubz_meta")
            .resizable(true)
            .default_width(255.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Book Metadata").size(16.0).strong().color(ACCENT_CYAN));
                ui.separator();

                let bg = if self.dark_mode { CARD_DARK } else { egui::Color32::from_rgb(241, 245, 249) };
                let border = if self.dark_mode { BORDER_DARK } else { egui::Color32::from_rgb(203, 213, 225) };
                egui::Frame::none()
                    .fill(bg)
                    .stroke(egui::Stroke::new(1.0_f32, border))
                    .rounding(8.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.label("Book Title:");
                        ui.text_edit_singleline(&mut self.meta.title);
                        ui.label("Author:");
                        ui.text_edit_singleline(&mut self.meta.author);
                        ui.label("Language:");
                        ui.text_edit_singleline(&mut self.meta.language);
                        ui.label(egui::RichText::new(format!("UUID: {}", &self.meta.book_uuid[..8])).small());
                    });

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if accent_button(ui, true, "+ HTML", ACCENT_CYAN).clicked() {
                        if let Some(files) = rfd::FileDialog::new().add_filter("HTML", &["html", "htm", "xhtml"]).pick_files() {
                            self.add_paths(files);
                        }
                    }
                    if accent_button(ui, true, "+ Folder", egui::Color32::from_rgb(71, 85, 105)).clicked() {
                        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                            self.add_paths(vec![dir]);
                        }
                    }
                });

                ui.add_space(12.0);
                let can_build = self.rx.is_none() && !self.chapters.is_empty();
                if accent_button(ui, can_build, "ðŸ“š Build EPUB3...", EMERALD).clicked() {
                    if let Some(out) = rfd::FileDialog::new()
                        .set_file_name("book.epub")
                        .add_filter("EPUB", &["epub"])
                        .save_file()
                    {
                        self.export_epub(out, ctx);
                    }
                }
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.columns(3, |cols| {
                stat_card(&mut cols[0], "CHAPTERS", &self.chapters.len().to_string(), ACCENT_INDIGO, self.dark_mode);
                stat_card(&mut cols[1], "LAST EPUB SIZE", &self.last_size_kb, EMERALD, self.dark_mode);
                stat_card(&mut cols[2], "BUILD TIME", &self.last_ms, AMBER, self.dark_mode);
            });
            ui.add_space(10.0);

            if self.chapters.is_empty() {
                let bg = if self.dark_mode { CARD_DARK } else { egui::Color32::from_rgb(241, 245, 249) };
                egui::Frame::none()
                    .fill(bg)
                    .stroke(egui::Stroke::new(1.0_f32, ACCENT_INDIGO))
                    .rounding(8.0)
                    .inner_margin(24.0)
                    .show(ui, |ui| {
                        ui.centered_and_justified(|ui| {
                            ui.label(egui::RichText::new("Drag & drop .html chapter files or a folder here.").size(15.0));
                        });
                    });
                return;
            }

            let mut swap_action: Option<(usize, usize)> = None;
            let mut remove_idx: Option<usize> = None;
            let total_ch = self.chapters.len();

            TableBuilder::new(ui)
                .striped(true)
                .resizable(true)
                .column(Column::initial(45.0))
                .column(Column::remainder().at_least(150.0))
                .column(Column::remainder().at_least(140.0))
                .column(Column::initial(110.0))
                .header(26.0, |mut header| {
                    header.col(|ui| { ui.strong("#"); });
                    header.col(|ui| { ui.strong("Chapter Title"); });
                    header.col(|ui| { ui.strong("Source File"); });
                    header.col(|ui| { ui.strong("Order"); });
                })
                .body(|body| {
                    body.rows(26.0, total_ch, |mut row| {
                        let i = row.index();
                        row.col(|ui| { ui.label(format!("{}", i + 1)); });
                        row.col(|ui| { ui.text_edit_singleline(&mut self.chapters[i].title); });
                        row.col(|ui| {
                            let fname = self.chapters[i]
                                .path
                                .file_name()
                                .map(|s| s.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            ui.label(fname).on_hover_text(self.chapters[i].path.display().to_string());
                        });
                        row.col(|ui| {
                            ui.horizontal(|ui| {
                                if ui.add_enabled(i > 0, egui::Button::new("â†‘")).clicked() {
                                    swap_action = Some((i, i - 1));
                                }
                                if ui.add_enabled(i + 1 < total_ch, egui::Button::new("â†“")).clicked() {
                                    swap_action = Some((i, i + 1));
                                }
                                if ui.button("âœ•").clicked() {
                                    remove_idx = Some(i);
                                }
                            });
                        });
                    });
                });

            if let Some((a, b)) = swap_action {
                self.chapters.swap(a, b);
            }
            if let Some(idx) = remove_idx {
                self.chapters.remove(idx);
            }
        });
    }
}

pub fn run_gui() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([920.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "PUBZ â€” HTML-to-EPUB3 Studio",
        options,
        Box::new(|_cc| Ok(Box::new(PubzApp::default()))),
    )
}
