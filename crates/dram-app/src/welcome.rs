//! Welcome Screen / Project Hub for `draM.`.
//!
//! Kept separate from the screenplay editor rendering logic while reusing
//! existing project, template, recent-file, theme, and recovery workflows.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};
use dram_core::{ProjectTemplate, ScriptLanguage};
use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, Vec2};
use fluent_bundle::FluentArgs;

use crate::app::DramApp;
use crate::i18n::UiLanguage;
use crate::settings::save_recent_files;
use crate::theme;

struct WelcomePalette {
    canvas_bg: Color32,
    card_bg: Color32,
    card_hover_bg: Color32,
    card_border: Color32,
    text_primary: Color32,
    text_secondary: Color32,
    text_muted: Color32,
    pill_bg: Color32,
}

impl WelcomePalette {
    const fn for_theme(dark: bool) -> Self {
        if dark {
            Self {
                canvas_bg: Color32::from_rgb(28, 29, 34),
                card_bg: Color32::from_rgb(36, 38, 44),
                card_hover_bg: Color32::from_rgb(44, 46, 54),
                card_border: Color32::from_rgb(54, 57, 66),
                text_primary: Color32::from_rgb(242, 243, 247),
                text_secondary: Color32::from_rgb(190, 194, 204),
                text_muted: Color32::from_rgb(132, 138, 152),
                pill_bg: Color32::from_rgb(46, 48, 56),
            }
        } else {
            Self {
                canvas_bg: Color32::from_rgb(244, 245, 247),
                card_bg: Color32::from_rgb(255, 255, 255),
                card_hover_bg: Color32::from_rgb(247, 248, 251),
                card_border: Color32::from_rgb(214, 218, 226),
                text_primary: Color32::from_rgb(24, 26, 32),
                text_secondary: Color32::from_rgb(72, 77, 88),
                text_muted: Color32::from_rgb(115, 121, 134),
                pill_bg: Color32::from_rgb(233, 236, 242),
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RecentProjectMeta {
    pub(crate) path: PathBuf,
    pub(crate) filename: String,
    pub(crate) location: String,
    pub(crate) modified_label: Option<String>,
    pub(crate) exists: bool,
}

pub(crate) fn inspect_recent_project(path: &Path) -> RecentProjectMeta {
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_string();
    let location = format_parent_location(path);
    let meta = fs::metadata(path).ok();
    let exists = meta.as_ref().is_some_and(fs::Metadata::is_file);
    let modified_label = meta.and_then(|m| m.modified().ok()).map(|st| {
        DateTime::<Local>::from(st)
            .format("%Y-%m-%d %H:%M")
            .to_string()
    });

    RecentProjectMeta {
        path: path.to_path_buf(),
        filename,
        location,
        modified_label,
        exists,
    }
}

fn format_parent_location(path: &Path) -> String {
    let parent = path.parent().unwrap_or_else(|| Path::new(""));
    let raw = parent.display().to_string();
    if let Some(home) = std::env::var_os("HOME").and_then(|h| h.into_string().ok()) {
        if !home.is_empty() && raw.starts_with(&home) {
            return format!("~{}", &raw[home.len()..]);
        }
    }
    raw
}

enum WelcomeAction {
    OpenRecent(PathBuf),
    MissingRecent(PathBuf),
    StartTemplate(ProjectTemplate),
}

impl DramApp {
    pub(crate) fn show_welcome_screen(&mut self, ctx: &egui::Context) {
        let wp = WelcomePalette::for_theme(self.dark_theme);
        let mut pending_action: Option<WelcomeAction> = None;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(wp.canvas_bg)
                    .inner_margin(Margin::same(24)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let avail_w = ui.available_width();
                        let container_w = avail_w.clamp(320.0, 920.0);
                        let side_pad = ((avail_w - container_w) * 0.5).max(0.0);

                        ui.horizontal(|ui| {
                            ui.add_space(side_pad);
                            ui.vertical(|ui| {
                                ui.set_width(container_w);
                                ui.add_space(12.0);

                                // 1. Header: Logo, Brand, Version, Settings & Language Controls
                                self.render_welcome_header(ui, &wp);

                                ui.add_space(28.0);

                                // 2. Welcome Greeting & Subtitle
                                ui.label(
                                    egui::RichText::new(self.i18n.t("welcome-greeting"))
                                        .size(26.0)
                                        .strong()
                                        .color(wp.text_primary),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(self.i18n.t("welcome-subtitle"))
                                        .size(13.5)
                                        .color(wp.text_secondary),
                                );

                                ui.add_space(20.0);

                                // 3. Main Actions
                                self.render_welcome_main_actions(ui, &wp);

                                if let Some(err) = &self.status_error {
                                    ui.add_space(12.0);
                                    egui::Frame::new()
                                        .fill(theme::ACCENT_CRIMSON_DARK)
                                        .corner_radius(CornerRadius::same(6))
                                        .inner_margin(Margin::symmetric(12, 8))
                                        .show(ui, |ui| {
                                            ui.label(
                                                egui::RichText::new(err)
                                                    .color(Color32::WHITE)
                                                    .small(),
                                            );
                                        });
                                }

                                ui.add_space(26.0);

                                // 4 & 5. Two-Column Layout: Project Templates | Recent Projects
                                let wide = container_w >= 680.0;
                                if wide {
                                    let col_gap = 24.0;
                                    let left_w = ((container_w - col_gap) * 0.45).floor();
                                    let right_w = (container_w - col_gap - left_w).max(200.0);
                                    ui.horizontal_top(|ui| {
                                        ui.vertical(|ui| {
                                            ui.set_width(left_w);
                                            if let Some(t) =
                                                self.render_welcome_templates(ui, &wp, left_w)
                                            {
                                                pending_action =
                                                    Some(WelcomeAction::StartTemplate(t));
                                            }
                                        });
                                        ui.add_space(col_gap);
                                        ui.vertical(|ui| {
                                            ui.set_width(right_w);
                                            if let Some(act) =
                                                self.render_welcome_recents(ui, &wp, right_w)
                                            {
                                                pending_action = Some(act);
                                            }
                                        });
                                    });
                                } else {
                                    if let Some(t) =
                                        self.render_welcome_templates(ui, &wp, container_w)
                                    {
                                        pending_action = Some(WelcomeAction::StartTemplate(t));
                                    }
                                    ui.add_space(20.0);
                                    if let Some(act) =
                                        self.render_welcome_recents(ui, &wp, container_w)
                                    {
                                        pending_action = Some(act);
                                    }
                                }

                                ui.add_space(24.0);

                                // 6. Bottom Section: Recovery Banner + Shortcuts + Suite Signature
                                self.render_welcome_footer(ui, &wp);
                            });
                        });
                    });
            });

        if let Some(action) = pending_action {
            match action {
                WelcomeAction::StartTemplate(template) => self.new_from_template(template),
                WelcomeAction::OpenRecent(path) => self.open_path(&path),
                WelcomeAction::MissingRecent(path) => {
                    let mut args = FluentArgs::new();
                    args.set("reason", path.display().to_string());
                    self.status_error = Some(self.i18n.t_args("error-open-failed", &args));
                    self.recent_files.retain(|p| p != &path);
                    save_recent_files(&self.recent_files);
                }
            }
        }
    }

    fn render_welcome_header(&mut self, ui: &mut egui::Ui, wp: &WelcomePalette) {
        ui.horizontal(|ui| {
            theme::draw_logo_mark(ui, 34.0);
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new("draM.")
                    .size(21.0)
                    .strong()
                    .color(wp.text_primary),
            );
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(wp.pill_bg)
                .corner_radius(CornerRadius::same(4))
                .inner_margin(Margin::symmetric(7, 3))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                            .size(11.0)
                            .monospace()
                            .color(wp.text_muted),
                    );
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // UI Language quick switch
                let next_lang = match self.i18n.active() {
                    UiLanguage::Tr => ("EN", UiLanguage::En),
                    UiLanguage::En => ("TR", UiLanguage::Tr),
                };
                if ui
                    .button(next_lang.0)
                    .on_hover_text(self.i18n.t("ui-language-label"))
                    .clicked()
                {
                    self.i18n.set_language(next_lang.1);
                }

                // Script Language selector
                let script_label = match self.doc.settings.script_language {
                    ScriptLanguage::Tr => "İÇ./DIŞ.",
                    ScriptLanguage::En => "INT./EXT.",
                };
                if ui
                    .button(script_label)
                    .on_hover_text(self.i18n.t("script-language-label"))
                    .clicked()
                {
                    let next = self.doc.settings.script_language.other();
                    self.doc.settings.set_script_language(next);
                }

                // Theme toggle
                let theme_btn = if self.dark_theme {
                    self.i18n.t("theme-light")
                } else {
                    self.i18n.t("theme-dark")
                };
                if ui
                    .button(theme_btn)
                    .on_hover_text(self.i18n.t("theme-label"))
                    .clicked()
                {
                    self.dark_theme = !self.dark_theme;
                }
            });
        });
    }

    fn render_welcome_main_actions(&mut self, ui: &mut egui::Ui, _wp: &WelcomePalette) {
        ui.horizontal_wrapped(|ui| {
            let primary = egui::Button::new(
                egui::RichText::new(self.i18n.t("welcome-new-project"))
                    .color(Color32::WHITE)
                    .strong(),
            )
            .fill(theme::ACCENT_CRIMSON)
            .min_size(Vec2::new(148.0, 34.0))
            .corner_radius(CornerRadius::same(5));
            if ui.add(primary).clicked() {
                self.new_document();
            }

            let open_btn = egui::Button::new(self.i18n.t("welcome-open-project"))
                .min_size(Vec2::new(168.0, 34.0))
                .corner_radius(CornerRadius::same(5));
            if ui.add(open_btn).clicked() {
                self.open_dram();
            }

            ui.menu_button(
                egui::RichText::new(format!("{} ▾", self.i18n.t("welcome-import-screenplay"))),
                |ui| {
                    if ui.button(self.i18n.t("menu-import-fountain")).clicked() {
                        self.import_fountain();
                        ui.close_menu();
                    }
                    if ui.button(self.i18n.t("menu-import-fdx")).clicked() {
                        self.import_fdx();
                        ui.close_menu();
                    }
                    if ui.button(self.i18n.t("menu-import-fadein")).clicked() {
                        self.import_fadein();
                        ui.close_menu();
                    }
                },
            );
        });
    }

    fn render_welcome_templates(
        &self,
        ui: &mut egui::Ui,
        wp: &WelcomePalette,
        width: f32,
    ) -> Option<ProjectTemplate> {
        ui.label(
            egui::RichText::new(self.i18n.t("welcome-templates-heading"))
                .size(13.0)
                .strong()
                .color(wp.text_secondary),
        );
        ui.add_space(8.0);

        let templates = [
            (
                ProjectTemplate::FeatureFilm,
                self.i18n.t("template-feature"),
                self.i18n.t("welcome-template-feature-desc"),
            ),
            (
                ProjectTemplate::ShortFilm,
                self.i18n.t("template-short"),
                self.i18n.t("welcome-template-short-desc"),
            ),
            (
                ProjectTemplate::TvEpisode,
                self.i18n.t("template-series"),
                self.i18n.t("welcome-template-series-desc"),
            ),
        ];

        let mut chosen = None;
        for (template, title, desc) in templates {
            if render_template_card(ui, wp, width, &title, &desc) {
                chosen = Some(template);
            }
            ui.add_space(8.0);
        }
        chosen
    }

    fn render_welcome_recents(
        &mut self,
        ui: &mut egui::Ui,
        wp: &WelcomePalette,
        width: f32,
    ) -> Option<WelcomeAction> {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(self.i18n.t("welcome-recent-heading"))
                    .size(13.0)
                    .strong()
                    .color(wp.text_secondary),
            );
            if !self.recent_files.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(
                            egui::RichText::new(self.i18n.t("menu-recent-clear"))
                                .color(wp.text_muted),
                        )
                        .clicked()
                    {
                        self.clear_recent_files();
                    }
                });
            }
        });
        ui.add_space(8.0);

        if self.recent_files.is_empty() {
            egui::Frame::new()
                .fill(wp.card_bg)
                .stroke(Stroke::new(1.0_f32, wp.card_border))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(16, 22))
                .show(ui, |ui| {
                    ui.set_width((width - 34.0).max(160.0));
                    ui.label(
                        egui::RichText::new(self.i18n.t("welcome-recent-empty"))
                            .color(wp.text_muted),
                    );
                });
            return None;
        }

        let mut action = None;
        let items: Vec<RecentProjectMeta> = self
            .recent_files
            .iter()
            .map(|p| inspect_recent_project(p))
            .collect();

        for item in items {
            if render_recent_row(ui, &self.i18n, wp, width, &item) {
                action = Some(if item.exists {
                    WelcomeAction::OpenRecent(item.path)
                } else {
                    WelcomeAction::MissingRecent(item.path)
                });
            }
            ui.add_space(6.0);
        }
        action
    }

    fn render_welcome_footer(&mut self, ui: &mut egui::Ui, wp: &WelcomePalette) {
        if self.pending_recovery_path.is_some() {
            egui::Frame::new()
                .fill(wp.card_bg)
                .stroke(Stroke::new(1.0_f32, theme::ACCENT_CRIMSON))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(self.i18n.t("welcome-recovery-banner"))
                                .color(wp.text_primary),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(self.i18n.t("btn-discard-recovery")).clicked() {
                                self.discard_pending_snapshot();
                            }
                            let recover_btn = egui::Button::new(
                                egui::RichText::new(self.i18n.t("btn-recover"))
                                    .color(Color32::WHITE),
                            )
                            .fill(theme::ACCENT_CRIMSON);
                            if ui.add(recover_btn).clicked() {
                                self.recover_pending_snapshot();
                            }
                        });
                    });
                });
            ui.add_space(12.0);
        }

        ui.separator();
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button(self.i18n.t("menu-shortcuts")).clicked() {
                self.show_shortcuts_dialog = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(self.i18n.t("about-suite"))
                        .small()
                        .color(wp.text_muted),
                );
            });
        });
    }
}

fn render_template_card(
    ui: &mut egui::Ui,
    wp: &WelcomePalette,
    width: f32,
    title: &str,
    desc: &str,
) -> bool {
    let desired = Vec2::new(width, 72.0);
    let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::click());
    let hovered = response.hovered() || response.has_focus();
    let fill = if hovered {
        wp.card_hover_bg
    } else {
        wp.card_bg
    };
    let border_color = if hovered {
        theme::ACCENT_CRIMSON
    } else {
        wp.card_border
    };

    let p = ui.painter();
    p.rect(
        rect,
        CornerRadius::same(6),
        fill,
        Stroke::new(1.0_f32, border_color),
        egui::StrokeKind::Inside,
    );
    if hovered {
        let accent_bar = egui::Rect::from_min_max(
            rect.min + egui::vec2(1.0, 8.0),
            egui::pos2(rect.min.x + 4.0, rect.max.y - 8.0),
        );
        p.rect_filled(accent_bar, 1.5, theme::ACCENT_CRIMSON);
    }

    let text_rect = rect.shrink2(egui::vec2(14.0, 10.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));
    child.vertical(|ui| {
        ui.label(
            egui::RichText::new(title)
                .size(14.0)
                .strong()
                .color(wp.text_primary),
        );
        ui.add_space(3.0);
        ui.label(egui::RichText::new(desc).size(12.0).color(wp.text_muted));
    });

    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), title)
    });

    let key_activate = response.has_focus()
        && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space));
    response.clicked() || key_activate
}

fn render_recent_row(
    ui: &mut egui::Ui,
    i18n: &crate::i18n::I18n,
    wp: &WelcomePalette,
    width: f32,
    item: &RecentProjectMeta,
) -> bool {
    let desired = Vec2::new(width, 54.0);
    let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::click());
    let hovered = response.hovered() || response.has_focus();
    let fill = if hovered {
        wp.card_hover_bg
    } else {
        wp.card_bg
    };
    let border_color = if hovered {
        theme::ACCENT_CRIMSON
    } else {
        wp.card_border
    };

    ui.painter().rect(
        rect,
        CornerRadius::same(6),
        fill,
        Stroke::new(1.0_f32, border_color),
        egui::StrokeKind::Inside,
    );

    let text_rect = rect.shrink2(egui::vec2(12.0, 8.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));
    child.vertical(|ui| {
        ui.horizontal(|ui| {
            let name_color = if item.exists {
                wp.text_primary
            } else {
                wp.text_muted
            };
            ui.label(
                egui::RichText::new(&item.filename)
                    .size(13.5)
                    .strong()
                    .color(name_color),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !item.exists {
                    ui.label(
                        egui::RichText::new(i18n.t("welcome-recent-missing"))
                            .small()
                            .color(theme::ACCENT_CRIMSON),
                    );
                } else if let Some(date) = &item.modified_label {
                    let mut args = FluentArgs::new();
                    args.set("date", date.as_str());
                    ui.label(
                        egui::RichText::new(i18n.t_args("welcome-recent-modified", &args))
                            .small()
                            .color(wp.text_muted),
                    );
                }
            });
        });
        ui.label(
            egui::RichText::new(&item.location)
                .size(11.5)
                .color(wp.text_muted),
        );
    });

    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            ui.is_enabled(),
            item.filename.as_str(),
        )
    });

    let key_activate = response.has_focus()
        && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space));
    response.clicked() || key_activate
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn inspect_recent_project_handles_existing_and_missing_files() {
        let tmp_dir = std::env::temp_dir().join(format!("dram_welcome_test_{}", Uuid::new_v4()));
        fs::create_dir_all(&tmp_dir).unwrap();
        let existing = tmp_dir.join("senaryo.dram");
        fs::write(&existing, b"test").unwrap();

        let ok_meta = inspect_recent_project(&existing);
        assert!(ok_meta.exists);
        assert_eq!(ok_meta.filename, "senaryo.dram");
        assert!(ok_meta.modified_label.is_some());

        let missing = tmp_dir.join("tasinmis.dram");
        let missing_meta = inspect_recent_project(&missing);
        assert!(!missing_meta.exists);
        assert_eq!(missing_meta.filename, "tasinmis.dram");
        assert!(missing_meta.modified_label.is_none());

        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn welcome_screen_transitions_into_editor_on_new_or_template() {
        let i18n = crate::i18n::I18n::new(UiLanguage::En);
        let mut app = DramApp::new(i18n, None);
        assert!(app.show_welcome);

        app.new_from_template(ProjectTemplate::FeatureFilm);
        assert!(!app.show_welcome);
        assert!(app.dirty);

        app.show_welcome = true;
        app.new_document();
        assert!(!app.show_welcome);
        assert!(!app.dirty);
    }
}
