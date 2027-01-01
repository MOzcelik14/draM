//! Modal and floating utility windows (print, find/replace, title page, reports, help).

use std::fs;

use dram_core::{
    breakdown_to_csv, diff_elements, extract_script_sides, generate_breakdown,
    list_scenes_for_sides, DiffKind, LayoutProfile, SidesOptions,
};
use dram_pdf::export_pdf_file;
use dram_print::{
    list_printers, open_pdf_in_default_viewer, print_document, render_temp_pdf, PrintError,
};
use eframe::egui;
use fluent_bundle::FluentArgs;

use crate::app::{DramApp, ReportTab};
use crate::theme;

impl DramApp {
    pub(crate) fn open_print_dialog(&mut self) {
        self.available_printers = list_printers();
        self.print_status = None;
        self.last_print_pdf = None;
        self.show_print_dialog = true;
    }

    pub(crate) fn show_print_window(&mut self, ctx: &egui::Context) {
        if !self.show_print_dialog {
            return;
        }
        let mut open = self.show_print_dialog;
        egui::Window::new(self.i18n.t("print-dialog-title"))
            .open(&mut open)
            .resizable(false)
            .default_width(380.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(self.i18n.t("print-printer"));
                    let selected_label = self
                        .print_options
                        .printer
                        .clone()
                        .unwrap_or_else(|| self.i18n.t("print-default-printer"));
                    egui::ComboBox::from_id_salt("printer_combo")
                        .selected_text(selected_label)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(
                                    self.print_options.printer.is_none(),
                                    self.i18n.t("print-default-printer"),
                                )
                                .clicked()
                            {
                                self.print_options.printer = None;
                            }
                            for printer in &self.available_printers {
                                let is_sel =
                                    self.print_options.printer.as_deref() == Some(printer.as_str());
                                if ui.selectable_label(is_sel, printer).clicked() {
                                    self.print_options.printer = Some(printer.clone());
                                }
                            }
                        });
                });

                ui.horizontal(|ui| {
                    ui.label(self.i18n.t("print-copies"));
                    ui.add(egui::DragValue::new(&mut self.print_options.copies).range(1..=99));
                });

                ui.horizontal(|ui| {
                    ui.label(self.i18n.t("print-page-range"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.print_page_range_input)
                            .desired_width(140.0),
                    );
                });

                if let Some(msg) = &self.print_status {
                    ui.label(msg);
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(self.i18n.t("print-btn")).clicked() {
                        self.print_options.page_range =
                            if self.print_page_range_input.trim().is_empty() {
                                None
                            } else {
                                Some(self.print_page_range_input.trim().to_string())
                            };
                        let profile = LayoutProfile::for_page_size(self.doc.settings.page_size);
                        if let Some(old) = self.last_print_pdf.take() {
                            let _ = fs::remove_file(old);
                        }
                        match print_document(&self.doc, &profile, &self.print_options) {
                            Ok(pdf_path) => {
                                self.last_print_pdf = Some(pdf_path);
                                self.print_status = Some(self.i18n.t("print-success"));
                            }
                            Err(PrintError::PrintCommand { message, pdf_path }) => {
                                self.last_print_pdf = Some(pdf_path);
                                self.print_status = Some(message);
                            }
                            Err(err) => {
                                self.print_status = Some(err.to_string());
                            }
                        }
                    }

                    if ui.button(self.i18n.t("print-open-viewer")).clicked() {
                        let profile = LayoutProfile::for_page_size(self.doc.settings.page_size);
                        let path_res = if let Some(existing) =
                            self.last_print_pdf.as_ref().filter(|p| p.exists())
                        {
                            Ok(existing.clone())
                        } else {
                            let res = render_temp_pdf(&self.doc, &profile);
                            if let Ok(ref p) = res {
                                self.last_print_pdf = Some(p.clone());
                            }
                            res
                        };
                        match path_res {
                            Ok(path) => {
                                if let Err(err) = open_pdf_in_default_viewer(&path) {
                                    self.print_status = Some(err.to_string());
                                }
                            }
                            Err(err) => self.print_status = Some(err.to_string()),
                        }
                    }

                    if ui.button(self.i18n.t("btn-close")).clicked() {
                        self.show_print_dialog = false;
                        if let Some(old) = self.last_print_pdf.take() {
                            let _ = fs::remove_file(old);
                        }
                    }
                });
            });
        if !open {
            self.show_print_dialog = false;
            if let Some(old) = self.last_print_pdf.take() {
                let _ = fs::remove_file(old);
            }
        }
    }

    pub(crate) fn show_find_replace_window(&mut self, ctx: &egui::Context) {
        if !self.show_find_replace {
            return;
        }
        let mut open = self.show_find_replace;
        egui::Window::new(self.i18n.t("menu-find-replace"))
            .open(&mut open)
            .resizable(false)
            .default_width(380.0)
            .show(ctx, |ui| {
                egui::Grid::new("find_replace_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(self.i18n.t("find-label"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.find_query).desired_width(220.0),
                        );
                        ui.end_row();

                        ui.label(self.i18n.t("replace-label"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.replace_text).desired_width(220.0),
                        );
                        ui.end_row();
                    });

                ui.checkbox(
                    &mut self.find_case_sensitive,
                    self.i18n.t("find-case-sensitive"),
                );

                if let Some(status) = &self.find_status {
                    ui.label(status);
                }

                ui.horizontal(|ui| {
                    if ui.button(self.i18n.t("find-next-btn")).clicked() {
                        self.find_next();
                    }
                    if ui.button(self.i18n.t("replace-btn")).clicked() {
                        self.replace_current();
                    }
                    if ui.button(self.i18n.t("replace-all-btn")).clicked() {
                        self.replace_all();
                    }
                    if ui.button(self.i18n.t("btn-close")).clicked() {
                        self.show_find_replace = false;
                    }
                });
            });
        if !open {
            self.show_find_replace = false;
        }
    }

    pub(crate) fn ensure_asset_texture(
        &mut self,
        ctx: &egui::Context,
        asset_path: &str,
    ) -> Option<egui::TextureId> {
        if let Some(tex) = self.asset_textures.get(asset_path) {
            return Some(tex.id());
        }
        let bytes = self.doc.assets.get(asset_path)?;
        let img = image::load_from_memory(bytes).ok()?.to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        let handle = ctx.load_texture(
            format!("dram_asset_{asset_path}"),
            color_image,
            egui::TextureOptions::LINEAR,
        );
        let id = handle.id();
        self.asset_textures.insert(asset_path.to_string(), handle);
        Some(id)
    }

    pub(crate) fn show_asset_preview_window(&mut self, ctx: &egui::Context) {
        let Some(asset_path) = self.preview_asset_path.clone() else {
            return;
        };
        let _ = self.ensure_asset_texture(ctx, &asset_path);
        let mut open = true;
        egui::Window::new(self.i18n.t("notes-preview-title"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(540.0)
            .show(ctx, |ui| {
                if let Some(tex) = self.asset_textures.get(&asset_path) {
                    let orig = tex.size_vec2();
                    let max_w = ui.available_width().clamp(240.0, 760.0);
                    let scale = (max_w / orig.x.max(1.0))
                        .min(520.0 / orig.y.max(1.0))
                        .min(1.0);
                    ui.image((tex.id(), orig * scale));
                }
            });
        if !open {
            self.preview_asset_path = None;
        }
    }

    pub(crate) fn show_title_page_window(&mut self, ctx: &egui::Context) {
        if !self.show_title_page_editor {
            return;
        }
        let mut open = self.show_title_page_editor;
        let palette = theme::paper_palette(self.dark_theme);
        egui::Window::new(self.i18n.t("title-page-heading"))
            .open(&mut open)
            .resizable(true)
            .default_width(720.0)
            .show(ctx, |ui| {
                let mut tp_changed = false;
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        egui::Grid::new("title_page_grid")
                            .num_columns(2)
                            .spacing([12.0, 8.0])
                            .show(ui, |ui| {
                                let tp = &mut self.doc.title_page;
                                let mut row =
                                    |label_key: &str, val: &mut String, multiline: bool| {
                                        ui.label(self.i18n.t(label_key));
                                        let changed = if multiline {
                                            ui.add(
                                                egui::TextEdit::multiline(val)
                                                    .desired_rows(2)
                                                    .desired_width(240.0),
                                            )
                                            .changed()
                                        } else {
                                            ui.add(
                                                egui::TextEdit::singleline(val)
                                                    .desired_width(240.0),
                                            )
                                            .changed()
                                        };
                                        if changed {
                                            tp_changed = true;
                                        }
                                        ui.end_row();
                                    };
                                row("tp-title", &mut tp.title, false);
                                row("tp-credit", &mut tp.credit, false);
                                row("tp-author", &mut tp.author, false);
                                row("tp-source", &mut tp.source, false);
                                row("tp-draft-date", &mut tp.draft_date, false);
                                row("tp-contact", &mut tp.contact, true);
                                row("tp-copyright", &mut tp.copyright, false);
                            });
                    });

                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(self.i18n.t("tp-preview-heading"))
                                .small()
                                .weak(),
                        );
                        ui.add_space(4.0);
                        let tp = &self.doc.title_page;
                        egui::Frame::new()
                            .fill(palette.paper_bg)
                            .stroke(egui::Stroke::new(1.0_f32, palette.paper_border))
                            .corner_radius(egui::CornerRadius::same(4))
                            .inner_margin(egui::Margin::same(16))
                            .show(ui, |ui| {
                                ui.set_width(250.0);
                                ui.set_min_height(320.0);
                                ui.vertical_centered(|ui| {
                                    ui.add_space(56.0);
                                    if !tp.title.trim().is_empty() {
                                        ui.label(
                                            egui::RichText::new(tp.title.trim())
                                                .monospace()
                                                .strong()
                                                .size(14.0)
                                                .color(palette.paper_ink),
                                        );
                                        ui.add_space(10.0);
                                    }
                                    let credit = if tp.credit.trim().is_empty()
                                        && !tp.author.trim().is_empty()
                                    {
                                        self.doc.settings.dictionary.label_written_by.as_str()
                                    } else {
                                        tp.credit.trim()
                                    };
                                    if !credit.is_empty() {
                                        ui.label(
                                            egui::RichText::new(credit)
                                                .monospace()
                                                .size(11.0)
                                                .color(palette.paper_ink),
                                        );
                                        ui.add_space(6.0);
                                    }
                                    if !tp.author.trim().is_empty() {
                                        ui.label(
                                            egui::RichText::new(tp.author.trim())
                                                .monospace()
                                                .size(11.5)
                                                .color(palette.paper_ink),
                                        );
                                        ui.add_space(8.0);
                                    }
                                    if !tp.source.trim().is_empty() {
                                        ui.label(
                                            egui::RichText::new(tp.source.trim())
                                                .monospace()
                                                .italics()
                                                .size(10.5)
                                                .color(palette.muted_text),
                                        );
                                    }
                                });
                                ui.add_space(80.0);
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        if !tp.contact.trim().is_empty() {
                                            ui.label(
                                                egui::RichText::new(tp.contact.trim())
                                                    .monospace()
                                                    .size(9.5)
                                                    .color(palette.paper_ink),
                                            );
                                        }
                                        if !tp.copyright.trim().is_empty() {
                                            ui.label(
                                                egui::RichText::new(tp.copyright.trim())
                                                    .monospace()
                                                    .size(9.5)
                                                    .color(palette.muted_text),
                                            );
                                        }
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::BOTTOM),
                                        |ui| {
                                            if !tp.draft_date.trim().is_empty() {
                                                ui.label(
                                                    egui::RichText::new(tp.draft_date.trim())
                                                        .monospace()
                                                        .size(9.5)
                                                        .color(palette.paper_ink),
                                                );
                                            }
                                        },
                                    );
                                });
                            });
                    });
                });
                if tp_changed {
                    self.mark_dirty();
                }
                ui.add_space(8.0);
                if ui.button(self.i18n.t("btn-close")).clicked() {
                    self.show_title_page_editor = false;
                }
            });
        if !open {
            self.show_title_page_editor = false;
        }
    }

    pub(crate) fn show_shortcuts_window(&mut self, ctx: &egui::Context) {
        if !self.show_shortcuts_dialog {
            return;
        }
        let mut open = self.show_shortcuts_dialog;
        egui::Window::new(self.i18n.t("shortcuts-title"))
            .open(&mut open)
            .resizable(false)
            .default_width(380.0)
            .show(ctx, |ui| {
                ui.label(self.i18n.t("shortcuts-body"));
                ui.add_space(10.0);
                if ui.button(self.i18n.t("btn-close")).clicked() {
                    self.show_shortcuts_dialog = false;
                }
            });
        if !open {
            self.show_shortcuts_dialog = false;
        }
    }

    pub(crate) fn show_about_window(&mut self, ctx: &egui::Context) {
        if !self.show_about_dialog {
            return;
        }
        let mut open = self.show_about_dialog;
        egui::Window::new(self.i18n.t("about-title"))
            .open(&mut open)
            .resizable(false)
            .default_width(380.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    theme::draw_logo_mark(ui, 48.0);
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.heading("draM.");
                        let mut ver_args = FluentArgs::new();
                        ver_args.set("version", env!("CARGO_PKG_VERSION"));
                        ui.label(
                            egui::RichText::new(self.i18n.t_args("about-version", &ver_args))
                                .weak(),
                        );
                    });
                });
                ui.add_space(10.0);
                ui.label(self.i18n.t("about-desc"));
                ui.add_space(4.0);
                ui.label(egui::RichText::new(self.i18n.t("about-suite")).weak());
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(self.i18n.t("about-license"))
                        .small()
                        .weak(),
                );
                ui.add_space(12.0);
                if ui.button(self.i18n.t("btn-close")).clicked() {
                    self.show_about_dialog = false;
                }
            });
        if !open {
            self.show_about_dialog = false;
        }
    }

    pub(crate) fn show_reports_window(&mut self, ctx: &egui::Context) {
        if !self.show_reports_dialog {
            return;
        }
        let breakdown = generate_breakdown(&self.doc);
        let mut open = self.show_reports_dialog;

        egui::Window::new(self.i18n.t("reports-title"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(540.0)
            .default_height(420.0)
            .show(ctx, |ui| {
                let mut sum_args = FluentArgs::new();
                sum_args.set("scenes", breakdown.total_scenes);
                sum_args.set("int", breakdown.interior_scenes);
                sum_args.set("ext", breakdown.exterior_scenes);
                sum_args.set("day", breakdown.day_scenes);
                sum_args.set("night", breakdown.night_scenes);
                ui.label(
                    egui::RichText::new(self.i18n.t_args("reports-summary", &sum_args)).strong(),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(
                            self.report_tab == ReportTab::Characters,
                            self.i18n.t("reports-tab-characters"),
                        )
                        .clicked()
                    {
                        self.report_tab = ReportTab::Characters;
                    }
                    if ui
                        .selectable_label(
                            self.report_tab == ReportTab::Locations,
                            self.i18n.t("reports-tab-locations"),
                        )
                        .clicked()
                    {
                        self.report_tab = ReportTab::Locations;
                    }
                    if ui
                        .selectable_label(
                            self.report_tab == ReportTab::Matrix,
                            self.i18n.t("reports-tab-matrix"),
                        )
                        .clicked()
                    {
                        self.report_tab = ReportTab::Matrix;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(self.i18n.t("reports-export-csv")).clicked() {
                            if let Some(mut path) = rfd::FileDialog::new()
                                .add_filter("CSV", &["csv"])
                                .set_file_name("senaryo_rapor.csv")
                                .save_file()
                            {
                                if path.extension().is_none() {
                                    path.set_extension("csv");
                                }
                                let csv = breakdown_to_csv(&breakdown);
                                match fs::write(&path, csv) {
                                    Ok(()) => {
                                        self.report_status = Some(self.i18n.t("reports-exported"));
                                    }
                                    Err(err) => {
                                        let mut args = FluentArgs::new();
                                        args.set("reason", err.to_string());
                                        self.report_status =
                                            Some(self.i18n.t_args("error-save-failed", &args));
                                    }
                                }
                            }
                        }
                    });
                });

                if let Some(status) = &self.report_status {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(status).small().weak());
                }

                ui.separator();

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.report_tab {
                        ReportTab::Characters => {
                            egui::Grid::new("reports_char_grid")
                                .num_columns(4)
                                .striped(true)
                                .spacing([18.0, 6.0])
                                .show(ui, |ui| {
                                    ui.strong(self.i18n.t("reports-col-name"));
                                    ui.strong(self.i18n.t("reports-col-scenes"));
                                    ui.strong(self.i18n.t("reports-col-lines"));
                                    ui.strong(self.i18n.t("reports-col-words"));
                                    ui.end_row();
                                    for ch in &breakdown.characters {
                                        ui.label(&ch.name);
                                        ui.label(ch.scene_count.to_string());
                                        ui.label(ch.dialogue_blocks.to_string());
                                        ui.label(ch.word_count.to_string());
                                        ui.end_row();
                                    }
                                });
                        }
                        ReportTab::Locations => {
                            egui::Grid::new("reports_loc_grid")
                                .num_columns(4)
                                .striped(true)
                                .spacing([18.0, 6.0])
                                .show(ui, |ui| {
                                    ui.strong(self.i18n.t("reports-col-location"));
                                    ui.strong(self.i18n.t("reports-col-scenes"));
                                    ui.strong(self.i18n.t("reports-col-int-ext"));
                                    ui.strong(self.i18n.t("reports-col-day-night"));
                                    ui.end_row();
                                    for loc in &breakdown.locations {
                                        ui.label(&loc.location);
                                        ui.label(loc.scene_count.to_string());
                                        ui.label(format!(
                                            "{} / {}",
                                            loc.interior_count, loc.exterior_count
                                        ));
                                        ui.label(format!(
                                            "{} / {}",
                                            loc.day_count, loc.night_count
                                        ));
                                        ui.end_row();
                                    }
                                });
                        }
                        ReportTab::Matrix => {
                            let scenes = list_scenes_for_sides(&self.doc);
                            let char_names: Vec<&str> = breakdown
                                .characters
                                .iter()
                                .map(|c| c.name.as_str())
                                .collect();
                            if scenes.is_empty() || char_names.is_empty() {
                                ui.label(
                                    egui::RichText::new(self.i18n.t("reports-matrix-empty")).weak(),
                                );
                            } else {
                                egui::ScrollArea::horizontal()
                                    .id_salt("reports_matrix_hscroll")
                                    .show(ui, |ui| {
                                        egui::Grid::new("reports_matrix_grid")
                                            .num_columns(1 + char_names.len())
                                            .striped(true)
                                            .spacing([12.0, 5.0])
                                            .show(ui, |ui| {
                                                ui.strong(self.i18n.t("reports-col-scene"));
                                                for name in &char_names {
                                                    ui.strong(*name);
                                                }
                                                ui.end_row();

                                                for s in &scenes {
                                                    let prefix = s
                                                        .number
                                                        .as_ref()
                                                        .map(|n| format!("{n}. "))
                                                        .unwrap_or_default();
                                                    let short: String =
                                                        s.heading.trim().chars().take(26).collect();
                                                    let mut label_text = format!("{prefix}{short}");
                                                    if s.omitted {
                                                        label_text.push_str(" [");
                                                        label_text.push_str(
                                                            &self.i18n.t("scene-omitted-badge"),
                                                        );
                                                        label_text.push(']');
                                                    }
                                                    let rt = if s.omitted {
                                                        egui::RichText::new(label_text)
                                                            .small()
                                                            .weak()
                                                    } else {
                                                        egui::RichText::new(label_text).small()
                                                    };
                                                    if ui
                                                        .add(egui::Button::new(rt).frame(false))
                                                        .clicked()
                                                    {
                                                        self.editor.focused_index = s.start_index;
                                                        self.editor.pending_focus =
                                                            Some(s.start_index);
                                                        self.view_mode =
                                                            crate::app::ViewMode::Editor;
                                                    }
                                                    for name in &char_names {
                                                        let present =
                                                            s.characters.iter().any(|c| c == *name);
                                                        if present {
                                                            let (rect, _) = ui.allocate_exact_size(
                                                                egui::vec2(12.0, 12.0),
                                                                egui::Sense::hover(),
                                                            );
                                                            ui.painter().rect_filled(
                                                                rect.shrink(1.0),
                                                                egui::CornerRadius::same(2),
                                                                theme::ACCENT_CRIMSON,
                                                            );
                                                        } else {
                                                            ui.label(
                                                                egui::RichText::new("·").weak(),
                                                            );
                                                        }
                                                    }
                                                    ui.end_row();
                                                }
                                            });
                                    });
                            }
                        }
                    });
            });

        if !open {
            self.show_reports_dialog = false;
            self.report_status = None;
        }
    }

    pub(crate) fn open_sides_dialog(&mut self, initial_scene: Option<usize>) {
        self.sides_selected_scenes.clear();
        self.sides_character_filter.clear();
        self.sides_status = None;
        if let Some(scene_idx) = initial_scene {
            self.sides_selected_scenes.insert(scene_idx);
        } else {
            for scene in list_scenes_for_sides(&self.doc) {
                if !scene.omitted {
                    self.sides_selected_scenes.insert(scene.start_index);
                }
            }
        }
        self.show_sides_dialog = true;
    }

    pub(crate) fn show_sides_window(&mut self, ctx: &egui::Context) {
        if !self.show_sides_dialog {
            return;
        }
        let scenes = list_scenes_for_sides(&self.doc);
        let breakdown = generate_breakdown(&self.doc);
        let mut open = self.show_sides_dialog;
        let mut close_clicked = false;

        egui::Window::new(self.i18n.t("sides-dialog-title"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(540.0)
            .default_height(460.0)
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(self.i18n.t("sides-dialog-desc"))
                        .small()
                        .weak(),
                );
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label(self.i18n.t("sides-character-filter"));
                    let selected_label = if self.sides_character_filter.is_empty() {
                        self.i18n.t("sides-all-characters")
                    } else {
                        self.sides_character_filter.clone()
                    };
                    egui::ComboBox::from_id_salt("sides_char_combo")
                        .selected_text(selected_label)
                        .width(200.0)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(
                                    self.sides_character_filter.is_empty(),
                                    self.i18n.t("sides-all-characters"),
                                )
                                .clicked()
                            {
                                self.sides_character_filter.clear();
                            }
                            for ch in &breakdown.characters {
                                if ui
                                    .selectable_label(
                                        self.sides_character_filter == ch.name,
                                        &ch.name,
                                    )
                                    .clicked()
                                {
                                    self.sides_character_filter = ch.name.clone();
                                    self.sides_selected_scenes.clear();
                                    for s in &scenes {
                                        if !s.omitted && s.characters.iter().any(|c| c == &ch.name)
                                        {
                                            self.sides_selected_scenes.insert(s.start_index);
                                        }
                                    }
                                }
                            }
                        });
                });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button(self.i18n.t("sides-select-all")).clicked() {
                        self.sides_selected_scenes.clear();
                        for s in &scenes {
                            if !s.omitted {
                                self.sides_selected_scenes.insert(s.start_index);
                            }
                        }
                    }
                    if ui.button(self.i18n.t("sides-select-none")).clicked() {
                        self.sides_selected_scenes.clear();
                    }
                    ui.checkbox(
                        &mut self.sides_include_title_page,
                        self.i18n.t("sides-include-title-page"),
                    );
                });

                ui.separator();

                let list_h = (ui.available_height() - 56.0).max(120.0);
                egui::ScrollArea::vertical()
                    .id_salt("sides_scene_scroll")
                    .max_height(list_h)
                    .show(ui, |ui| {
                        for s in &scenes {
                            let mut checked = self.sides_selected_scenes.contains(&s.start_index);
                            let prefix = s
                                .number
                                .as_ref()
                                .map(|n| format!("{n}. "))
                                .unwrap_or_default();
                            let mut title = format!(
                                "{prefix}{}",
                                if s.heading.trim().is_empty() {
                                    "..."
                                } else {
                                    s.heading.trim()
                                }
                            );
                            if s.locked {
                                title.push_str(" [L]");
                            }
                            if s.omitted {
                                title.push_str(" [");
                                title.push_str(&self.i18n.t("scene-omitted-badge"));
                                title.push(']');
                            }
                            let label = if s.omitted {
                                egui::RichText::new(title).weak()
                            } else {
                                egui::RichText::new(title)
                            };
                            if ui.checkbox(&mut checked, label).changed() {
                                if checked {
                                    self.sides_selected_scenes.insert(s.start_index);
                                } else {
                                    self.sides_selected_scenes.remove(&s.start_index);
                                }
                            }
                        }
                    });

                ui.separator();

                ui.horizontal(|ui| {
                    let mut count_args = FluentArgs::new();
                    count_args.set("count", self.sides_selected_scenes.len());
                    ui.label(
                        egui::RichText::new(self.i18n.t_args("sides-selected-count", &count_args))
                            .small()
                            .weak(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(self.i18n.t("btn-close")).clicked() {
                            close_clicked = true;
                        }
                        let can_export = !self.sides_selected_scenes.is_empty();
                        if ui
                            .add_enabled(
                                can_export,
                                egui::Button::new(self.i18n.t("sides-export-btn")),
                            )
                            .clicked()
                        {
                            self.export_sides_pdf();
                        }
                    });
                });

                if let Some(status) = &self.sides_status {
                    ui.label(egui::RichText::new(status).small().weak());
                }
            });

        if !open || close_clicked {
            self.show_sides_dialog = false;
            self.sides_status = None;
        }
    }

    fn export_sides_pdf(&mut self) {
        let default_name = if self.sides_character_filter.is_empty() {
            "sides.pdf".to_string()
        } else {
            let safe: String = self
                .sides_character_filter
                .chars()
                .map(|c| {
                    if c.is_alphanumeric() || c == '-' || c == '_' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            format!("sides_{safe}.pdf")
        };
        let Some(mut path) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .set_file_name(&default_name)
            .save_file()
        else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension("pdf");
        }
        let mut scene_indices: Vec<usize> = self.sides_selected_scenes.iter().copied().collect();
        scene_indices.sort_unstable();
        let title_suffix = if self.sides_character_filter.is_empty() {
            Some(self.i18n.t("sides-title-suffix-generic"))
        } else {
            let mut args = FluentArgs::new();
            args.set("name", self.sides_character_filter.clone());
            Some(self.i18n.t_args("sides-title-suffix-character", &args))
        };
        let sides_doc = extract_script_sides(
            &self.doc,
            &SidesOptions {
                scene_indices,
                character_filter: (!self.sides_character_filter.is_empty())
                    .then(|| self.sides_character_filter.clone()),
                include_title_page: self.sides_include_title_page,
                title_suffix,
            },
        );
        let profile = LayoutProfile::for_page_size(sides_doc.settings.page_size);
        match export_pdf_file(&path, &sides_doc, &profile) {
            Ok(()) => {
                self.sides_status = Some(self.i18n.t("sides-export-ok"));
                self.status_error = None;
            }
            Err(err) => {
                let mut args = FluentArgs::new();
                args.set("reason", err.to_string());
                self.sides_status = Some(self.i18n.t_args("error-pdf-failed", &args));
            }
        }
    }

    pub(crate) fn show_snapshots_window(&mut self, ctx: &egui::Context) {
        if !self.show_snapshots_dialog {
            return;
        }
        let mut open = self.show_snapshots_dialog;
        let mut close_clicked = false;
        let mut restore_req: Option<uuid::Uuid> = None;
        let mut delete_req: Option<uuid::Uuid> = None;

        egui::Window::new(self.i18n.t("snapshots-dialog-title"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(820.0)
            .default_height(520.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(self.i18n.t("snapshots-label-input"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.snapshot_label_input)
                            .desired_width(240.0)
                            .hint_text(self.i18n.t("snapshots-label-hint")),
                    );
                    if ui.button(self.i18n.t("snapshots-create-btn")).clicked() {
                        let label = std::mem::take(&mut self.snapshot_label_input);
                        let id = self.doc.create_snapshot(label);
                        self.selected_snapshot_id = Some(id);
                        self.mark_dirty();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.checkbox(
                            &mut self.diff_only_changes,
                            self.i18n.t("snapshots-only-changes"),
                        );
                    });
                });

                ui.separator();

                let body_h = (ui.available_height() - 36.0).max(200.0);
                ui.horizontal_top(|ui| {
                    // Left column: snapshot list
                    ui.vertical(|ui| {
                        ui.set_width(250.0);
                        ui.strong(self.i18n.t("snapshots-list-heading"));
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical()
                            .id_salt("snapshots_list_scroll")
                            .max_height(body_h - 24.0)
                            .show(ui, |ui| {
                                if self.doc.snapshots.is_empty() {
                                    ui.label(
                                        egui::RichText::new(self.i18n.t("snapshots-empty"))
                                            .small()
                                            .weak(),
                                    );
                                } else {
                                    for snap in self.doc.snapshots.iter().rev() {
                                        let is_sel = self.selected_snapshot_id == Some(snap.id);
                                        let fill = if is_sel {
                                            theme::ACCENT_CRIMSON_DARK
                                        } else {
                                            ui.visuals().faint_bg_color
                                        };
                                        let resp = egui::Frame::new()
                                            .fill(fill)
                                            .corner_radius(egui::CornerRadius::same(4))
                                            .inner_margin(egui::Margin::symmetric(8, 6))
                                            .show(ui, |ui| {
                                                ui.set_width(ui.available_width());
                                                let title_color = if is_sel {
                                                    egui::Color32::WHITE
                                                } else {
                                                    ui.visuals().text_color()
                                                };
                                                let sub_color = if is_sel {
                                                    egui::Color32::from_rgb(240, 222, 222)
                                                } else {
                                                    ui.visuals().weak_text_color()
                                                };
                                                ui.label(
                                                    egui::RichText::new(&snap.label)
                                                        .strong()
                                                        .color(title_color),
                                                );
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{}  ({})",
                                                        snap.created_at.format("%Y-%m-%d %H:%M"),
                                                        snap.elements.len()
                                                    ))
                                                    .small()
                                                    .color(sub_color),
                                                );
                                                ui.add_space(4.0);
                                                ui.horizontal(|ui| {
                                                    if ui
                                                        .small_button(
                                                            self.i18n.t("snapshots-restore-btn"),
                                                        )
                                                        .clicked()
                                                    {
                                                        restore_req = Some(snap.id);
                                                    }
                                                    if ui
                                                        .small_button(
                                                            self.i18n.t("snapshots-delete-btn"),
                                                        )
                                                        .clicked()
                                                    {
                                                        delete_req = Some(snap.id);
                                                    }
                                                });
                                            })
                                            .response
                                            .interact(egui::Sense::click());
                                        if resp.clicked() {
                                            self.selected_snapshot_id = Some(snap.id);
                                        }
                                        ui.add_space(4.0);
                                    }
                                }
                            });
                    });

                    ui.separator();

                    // Right column: diff against current document
                    ui.vertical(|ui| {
                        let Some(sel_id) = self.selected_snapshot_id else {
                            ui.label(
                                egui::RichText::new(self.i18n.t("snapshots-select-prompt")).weak(),
                            );
                            return;
                        };
                        let Some(snap) = self.doc.snapshots.iter().find(|s| s.id == sel_id) else {
                            return;
                        };
                        let diff = diff_elements(&snap.elements, &self.doc.elements);
                        let mut stats_args = FluentArgs::new();
                        stats_args.set("added", diff.added);
                        stats_args.set("removed", diff.removed);
                        stats_args.set("unchanged", diff.unchanged);
                        ui.label(
                            egui::RichText::new(
                                self.i18n.t_args("snapshots-diff-stats", &stats_args),
                            )
                            .strong(),
                        );
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical()
                            .id_salt("snapshots_diff_scroll")
                            .max_height(body_h - 24.0)
                            .show(ui, |ui| {
                                let mut shown_any = false;
                                for line in &diff.lines {
                                    if self.diff_only_changes && line.kind == DiffKind::Unchanged {
                                        continue;
                                    }
                                    shown_any = true;
                                    let (prefix, bg, fg) = match line.kind {
                                        DiffKind::Added => (
                                            "+ ",
                                            egui::Color32::from_rgba_unmultiplied(46, 125, 76, 48),
                                            egui::Color32::from_rgb(130, 225, 160),
                                        ),
                                        DiffKind::Removed => (
                                            "- ",
                                            egui::Color32::from_rgba_unmultiplied(168, 52, 52, 52),
                                            egui::Color32::from_rgb(245, 145, 145),
                                        ),
                                        DiffKind::Unchanged => (
                                            "  ",
                                            egui::Color32::TRANSPARENT,
                                            ui.visuals().weak_text_color(),
                                        ),
                                    };
                                    egui::Frame::new()
                                        .fill(bg)
                                        .inner_margin(egui::Margin::symmetric(6, 2))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{prefix}{}",
                                                    line.text
                                                ))
                                                .monospace()
                                                .color(fg),
                                            );
                                        });
                                }
                                if !shown_any {
                                    ui.label(
                                        egui::RichText::new(self.i18n.t("snapshots-no-changes"))
                                            .weak(),
                                    );
                                }
                            });
                    });
                });

                ui.separator();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(self.i18n.t("btn-close")).clicked() {
                        close_clicked = true;
                    }
                });
            });

        if let Some(id) = restore_req {
            if self.doc.restore_snapshot(id) {
                self.undo.clear();
                self.editor.focused_index = 0;
                self.mark_dirty();
            }
        }
        if let Some(id) = delete_req {
            if self.doc.delete_snapshot(id) {
                if self.selected_snapshot_id == Some(id) {
                    self.selected_snapshot_id = self.doc.snapshots.last().map(|s| s.id);
                }
                self.mark_dirty();
            }
        }
        if !open || close_clicked {
            self.show_snapshots_dialog = false;
        }
    }

    pub(crate) fn show_command_palette_window(&mut self, ctx: &egui::Context) {
        if !self.show_command_palette {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_command_palette = false;
            return;
        }

        enum PaletteAction {
            NewDoc,
            OpenDram,
            Save,
            ExportPdf,
            ExportSides,
            OpenPrint,
            OpenSnapshots,
            OpenReports,
            OpenMatrix,
            OpenTitlePage,
            OpenFind,
            ToggleFocus,
            ToggleBeatBoard,
            ToggleTableRead,
            ToggleTheme,
            RenumberScenes,
            LockAllScenes,
            UnlockAllScenes,
            OpenHub,
            JumpToScene(usize),
        }

        let mut entries: Vec<(String, String, PaletteAction)> = vec![
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-new"),
                PaletteAction::NewDoc,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-open"),
                PaletteAction::OpenDram,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-save"),
                PaletteAction::Save,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-export-pdf"),
                PaletteAction::ExportPdf,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-export-sides"),
                PaletteAction::ExportSides,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-print"),
                PaletteAction::OpenPrint,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-snapshots"),
                PaletteAction::OpenSnapshots,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-reports"),
                PaletteAction::OpenReports,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("reports-tab-matrix"),
                PaletteAction::OpenMatrix,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-title-page"),
                PaletteAction::OpenTitlePage,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-find-replace"),
                PaletteAction::OpenFind,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("focus-mode-toggle"),
                PaletteAction::ToggleFocus,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("view-beat-board"),
                PaletteAction::ToggleBeatBoard,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("view-table-read"),
                PaletteAction::ToggleTableRead,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("palette-toggle-theme"),
                PaletteAction::ToggleTheme,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-renumber-scenes"),
                PaletteAction::RenumberScenes,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-lock-all-scenes"),
                PaletteAction::LockAllScenes,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("menu-unlock-all-scenes"),
                PaletteAction::UnlockAllScenes,
            ),
            (
                self.i18n.t("palette-cat-cmd"),
                self.i18n.t("welcome-menu-hub"),
                PaletteAction::OpenHub,
            ),
        ];

        for s in list_scenes_for_sides(&self.doc) {
            let prefix = s
                .number
                .as_ref()
                .map(|n| format!("{n}. "))
                .unwrap_or_default();
            let heading = if s.heading.trim().is_empty() {
                "..."
            } else {
                s.heading.trim()
            };
            entries.push((
                self.i18n.t("palette-cat-scene"),
                format!("{prefix}{heading}"),
                PaletteAction::JumpToScene(s.start_index),
            ));
        }

        let needle = dram_core::text::to_lower_tr(self.palette_query.trim());
        let filtered: Vec<(String, String, PaletteAction)> = entries
            .into_iter()
            .filter(|(cat, label, _)| {
                if needle.is_empty() {
                    return true;
                }
                let hay = dram_core::text::to_lower_tr(&format!("{cat} {label}"));
                hay.contains(&needle)
            })
            .collect();

        let mut open = self.show_command_palette;
        let mut chosen: Option<PaletteAction> = None;

        egui::Window::new(self.i18n.t("palette-title"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 90.0))
            .fixed_size(egui::vec2(520.0, 340.0))
            .show(ctx, |ui| {
                let te = ui.add(
                    egui::TextEdit::singleline(&mut self.palette_query)
                        .desired_width(f32::INFINITY)
                        .hint_text(self.i18n.t("palette-hint")),
                );
                if self.palette_focus_pending {
                    te.request_focus();
                    self.palette_focus_pending = false;
                }
                let enter_pressed =
                    te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                ui.add_space(6.0);
                ui.separator();

                let mut first_action: Option<PaletteAction> = None;
                egui::ScrollArea::vertical()
                    .id_salt("palette_results_scroll")
                    .max_height(265.0)
                    .show(ui, |ui| {
                        if filtered.is_empty() {
                            ui.label(egui::RichText::new(self.i18n.t("palette-no-results")).weak());
                        }
                        for (idx, (cat, label, action)) in filtered.into_iter().enumerate() {
                            let row = ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("[{cat}]"))
                                        .small()
                                        .color(theme::ACCENT_CRIMSON),
                                );
                                let clicked = ui
                                    .add(egui::Button::new(egui::RichText::new(label)).frame(false))
                                    .clicked();
                                clicked
                            });
                            if idx == 0 && enter_pressed {
                                first_action = Some(action);
                            } else if row.inner {
                                chosen = Some(action);
                                break;
                            }
                        }
                    });
                if chosen.is_none() {
                    chosen = first_action;
                }
            });

        if !open {
            self.show_command_palette = false;
        }
        if let Some(action) = chosen {
            self.show_command_palette = false;
            self.palette_query.clear();
            match action {
                PaletteAction::NewDoc => self.new_document(),
                PaletteAction::OpenDram => self.open_dram(),
                PaletteAction::Save => self.save_current(),
                PaletteAction::ExportPdf => self.export_pdf(),
                PaletteAction::ExportSides => self.open_sides_dialog(None),
                PaletteAction::OpenPrint => self.open_print_dialog(),
                PaletteAction::OpenSnapshots => {
                    self.selected_snapshot_id = self.doc.snapshots.last().map(|s| s.id);
                    self.show_snapshots_dialog = true;
                }
                PaletteAction::OpenReports => {
                    self.report_tab = ReportTab::Characters;
                    self.show_reports_dialog = true;
                }
                PaletteAction::OpenMatrix => {
                    self.report_tab = ReportTab::Matrix;
                    self.show_reports_dialog = true;
                }
                PaletteAction::OpenTitlePage => self.show_title_page_editor = true,
                PaletteAction::OpenFind => self.show_find_replace = true,
                PaletteAction::ToggleFocus => self.focus_mode = !self.focus_mode,
                PaletteAction::ToggleBeatBoard => {
                    self.view_mode = match self.view_mode {
                        crate::app::ViewMode::BeatBoard => crate::app::ViewMode::Editor,
                        _ => crate::app::ViewMode::BeatBoard,
                    };
                }
                PaletteAction::ToggleTableRead => {
                    self.view_mode = match self.view_mode {
                        crate::app::ViewMode::TableRead => crate::app::ViewMode::Editor,
                        _ => crate::app::ViewMode::TableRead,
                    };
                }
                PaletteAction::ToggleTheme => self.dark_theme = !self.dark_theme,
                PaletteAction::RenumberScenes => {
                    self.doc.renumber_scenes();
                    self.mark_dirty();
                }
                PaletteAction::LockAllScenes => {
                    self.doc.lock_all_scene_numbers();
                    self.mark_dirty();
                }
                PaletteAction::UnlockAllScenes => {
                    self.doc.unlock_all_scene_numbers();
                    self.mark_dirty();
                }
                PaletteAction::OpenHub => self.show_welcome = true,
                PaletteAction::JumpToScene(idx) => {
                    self.view_mode = crate::app::ViewMode::Editor;
                    self.editor.focused_index = idx;
                    self.editor.pending_focus = Some(idx);
                }
            }
        }
    }
}
