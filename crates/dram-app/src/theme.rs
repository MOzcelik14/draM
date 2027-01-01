//! Typography and Fade In-inspired visual theme configuration for `dram-app`.

use dram_core::InlineStyle;
use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Margin, Stroke, Vec2,
};

const COURIER_PRIME_REGULAR: &[u8] =
    include_bytes!("../../../assets/fonts/CourierPrime-Regular.ttf");
const COURIER_PRIME_BOLD: &[u8] = include_bytes!("../../../assets/fonts/CourierPrime-Bold.ttf");
const COURIER_PRIME_ITALIC: &[u8] = include_bytes!("../../../assets/fonts/CourierPrime-Italic.ttf");
const COURIER_PRIME_BOLD_ITALIC: &[u8] =
    include_bytes!("../../../assets/fonts/CourierPrime-BoldItalic.ttf");

/// Signature crimson accent used for active format items and active navigator scene cards.
pub const ACCENT_CRIMSON: Color32 = Color32::from_rgb(163, 29, 29);
/// Muted crimson card fill for active scene cards in the navigator.
pub const ACCENT_CRIMSON_DARK: Color32 = Color32::from_rgb(120, 22, 22);

/// Returns the registered [`FontFamily`] matching `style` (Regular, Bold, Italic, or BoldItalic).
#[must_use]
pub fn font_family_for_style(style: InlineStyle) -> FontFamily {
    match (style.bold, style.italic) {
        (false, false) => FontFamily::Monospace,
        (true, false) => FontFamily::Name("courier_bold".into()),
        (false, true) => FontFamily::Name("courier_italic".into()),
        (true, true) => FontFamily::Name("courier_bold_italic".into()),
    }
}

/// Registers embedded Courier Prime fonts for authentic screenplay typography in the editor.
pub fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "courier_prime_regular".to_string(),
        FontData::from_static(COURIER_PRIME_REGULAR).into(),
    );
    fonts.font_data.insert(
        "courier_prime_bold".to_string(),
        FontData::from_static(COURIER_PRIME_BOLD).into(),
    );
    fonts.font_data.insert(
        "courier_prime_italic".to_string(),
        FontData::from_static(COURIER_PRIME_ITALIC).into(),
    );
    fonts.font_data.insert(
        "courier_prime_bold_italic".to_string(),
        FontData::from_static(COURIER_PRIME_BOLD_ITALIC).into(),
    );

    let fallback: Vec<String> = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
        mono.insert(0, "courier_prime_regular".to_string());
    }

    for (family_name, font_key) in [
        ("courier_bold", "courier_prime_bold"),
        ("courier_italic", "courier_prime_italic"),
        ("courier_bold_italic", "courier_prime_bold_italic"),
    ] {
        let mut chain = Vec::with_capacity(fallback.len() + 1);
        chain.push(font_key.to_string());
        chain.extend(fallback.iter().cloned());
        fonts
            .families
            .insert(FontFamily::Name(family_name.into()), chain);
    }

    ctx.set_fonts(fonts);
    ctx.set_zoom_factor(1.08);
}

/// Color tokens for the screenplay desk and crisp white paper sheet.
pub struct PaperPalette {
    /// Background behind the centered screenplay sheet.
    pub desk_bg: Color32,
    /// Screenplay paper sheet fill (always crisp white like Fade In).
    pub paper_bg: Color32,
    /// Screenplay paper sheet 1px border.
    pub paper_border: Color32,
    /// Primary ink color on the paper sheet.
    pub paper_ink: Color32,
    /// Subtle highlight for the currently focused element row on the paper sheet.
    pub active_row_bg: Color32,
    /// Muted text color for secondary annotations (synopsis, notes, badges).
    pub muted_text: Color32,
}

/// Returns the [`PaperPalette`] matching `dark` mode.
#[must_use]
pub const fn paper_palette(dark: bool) -> PaperPalette {
    if dark {
        PaperPalette {
            desk_bg: Color32::from_rgb(47, 49, 54),
            paper_bg: Color32::from_rgb(255, 255, 255),
            paper_border: Color32::from_rgb(32, 34, 38),
            paper_ink: Color32::from_rgb(18, 19, 22),
            active_row_bg: Color32::from_rgb(242, 244, 248),
            muted_text: Color32::from_rgb(107, 114, 128),
        }
    } else {
        PaperPalette {
            desk_bg: Color32::from_rgb(228, 231, 236),
            paper_bg: Color32::from_rgb(255, 255, 255),
            paper_border: Color32::from_rgb(203, 208, 218),
            paper_ink: Color32::from_rgb(18, 19, 22),
            active_row_bg: Color32::from_rgb(242, 244, 248),
            muted_text: Color32::from_rgb(107, 114, 128),
        }
    }
}

/// Applies consistent spacing, corner radii, and Fade In-inspired studio dark/light colors to `ctx`.
pub fn apply_theme(ctx: &egui::Context, dark: bool) {
    let mut visuals = if dark {
        let mut v = egui::Visuals::dark();
        v.panel_fill = Color32::from_rgb(38, 39, 43);
        v.window_fill = Color32::from_rgb(42, 44, 49);
        v.extreme_bg_color = Color32::from_rgb(30, 31, 35);
        v.faint_bg_color = Color32::from_rgb(48, 50, 56);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(56, 58, 65));
        v.widgets.inactive.bg_fill = Color32::from_rgb(52, 54, 61);
        v.widgets.hovered.bg_fill = Color32::from_rgb(64, 67, 75);
        v.widgets.active.bg_fill = ACCENT_CRIMSON;
        v.selection.bg_fill = ACCENT_CRIMSON;
        v
    } else {
        let mut v = egui::Visuals::light();
        v.panel_fill = Color32::from_rgb(244, 245, 247);
        v.window_fill = Color32::from_rgb(255, 255, 255);
        v.extreme_bg_color = Color32::from_rgb(236, 238, 242);
        v.faint_bg_color = Color32::from_rgb(238, 240, 244);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(214, 218, 226));
        v.widgets.inactive.bg_fill = Color32::from_rgb(233, 236, 241);
        v.widgets.hovered.bg_fill = Color32::from_rgb(220, 224, 232);
        v.widgets.active.bg_fill = ACCENT_CRIMSON;
        v.selection.bg_fill = ACCENT_CRIMSON;
        v
    };

    visuals.window_corner_radius = CornerRadius::same(6);
    visuals.menu_corner_radius = CornerRadius::same(4);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(4);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(4);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(4);
    visuals.widgets.active.corner_radius = CornerRadius::same(4);

    ctx.set_visuals(visuals);

    ctx.style_mut(|style| {
        style.spacing.item_spacing = Vec2::new(7.0, 5.0);
        style.spacing.button_padding = Vec2::new(10.0, 5.0);
        style.spacing.interact_size.y = 24.0;
        style.spacing.window_margin = Margin::same(12);
        style.spacing.menu_margin = Margin::same(6);
    });
}

/// Draws the `draM.` Sayfa & Kadraj monogram mark at `size × size` logical pixels.
pub fn draw_logo_mark(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    let p = ui.painter();
    let s = size / 64.0;
    let pt = |x: f32, y: f32| egui::pos2(rect.min.x + x * s, rect.min.y + y * s);

    // Base rounded square
    p.rect(
        rect,
        CornerRadius::same((15.0 * s).round().max(2.0) as u8),
        Color32::from_rgb(26, 27, 32),
        Stroke::new((1.5 * s).max(1.0), Color32::from_rgb(46, 49, 59)),
        egui::StrokeKind::Inside,
    );

    let cream = Color32::from_rgb(245, 243, 238);
    let cream_shade = Color32::from_rgb(223, 219, 208);
    let ferrule = Color32::from_rgb(196, 200, 208);
    let wood = Color32::from_rgb(217, 182, 132);
    let graphite = Color32::from_rgb(42, 45, 54);

    // Left leg: crimson eraser cap + silver ferrule
    p.rect_filled(
        egui::Rect::from_min_max(pt(15.0, 45.0), pt(22.0, 51.0)),
        (2.0 * s).max(1.0),
        ACCENT_CRIMSON,
    );
    p.rect_filled(
        egui::Rect::from_min_max(pt(15.0, 41.5), pt(22.0, 45.5)),
        0.0,
        ferrule,
    );

    // M-shaped pencil body (symmetric, x: 15..49)
    // Left vertical stem
    p.rect_filled(
        egui::Rect::from_min_max(pt(15.0, 16.0), pt(22.0, 41.5)),
        0.0,
        cream,
    );
    // Right vertical stem
    p.rect_filled(
        egui::Rect::from_min_max(pt(42.0, 16.0), pt(49.0, 41.5)),
        0.0,
        cream,
    );
    // Left diagonal (subtle shaded face)
    p.add(egui::Shape::convex_polygon(
        vec![
            pt(15.0, 16.0),
            pt(22.0, 16.0),
            pt(35.0, 32.5),
            pt(32.0, 36.5),
            pt(29.0, 32.5),
        ],
        cream_shade,
        Stroke::NONE,
    ));
    // Right diagonal
    p.add(egui::Shape::convex_polygon(
        vec![
            pt(42.0, 16.0),
            pt(49.0, 16.0),
            pt(35.0, 32.5),
            pt(32.0, 36.5),
            pt(29.0, 32.5),
        ],
        cream,
        Stroke::NONE,
    ));

    // Rounded top shoulders of the M
    p.circle_filled(pt(18.5, 16.0), 3.5 * s, cream);
    p.circle_filled(pt(45.5, 16.0), 3.5 * s, cream);

    // Right leg: sharpened wood cone + graphite tip
    p.add(egui::Shape::convex_polygon(
        vec![pt(42.0, 41.5), pt(49.0, 41.5), pt(45.5, 51.5)],
        wood,
        Stroke::NONE,
    ));
    p.add(egui::Shape::convex_polygon(
        vec![pt(44.1, 47.5), pt(46.9, 47.5), pt(45.5, 51.5)],
        graphite,
        Stroke::NONE,
    ));
}

/// Generates a 64×64 RGBA window/taskbar icon matching `assets/logo-mark.svg`.
#[must_use]
pub fn app_icon() -> egui::IconData {
    const W: usize = 64;
    const H: usize = 64;
    let mut rgba = vec![0u8; W * H * 4];

    let mut set_px = |x: usize, y: usize, c: [u8; 4]| {
        if x < W && y < H {
            let i = (y * W + x) * 4;
            rgba[i..i + 4].copy_from_slice(&c);
        }
    };

    let bg = [26, 27, 32, 255];
    let border = [46, 49, 59, 255];
    let cream = [245, 243, 238, 255];
    let shade = [223, 219, 208, 255];
    let ferrule = [196, 200, 208, 255];
    let crimson = [163, 29, 29, 255];
    let wood = [217, 182, 132, 255];
    let graphite = [42, 45, 54, 255];

    // Rounded square (x, y in 2..62, radius 15)
    for y in 2..62 {
        for x in 2..62 {
            let dx = if x < 17 {
                17 - x
            } else if x >= 47 {
                x - 46
            } else {
                0
            };
            let dy = if y < 17 {
                17 - y
            } else if y >= 47 {
                y - 46
            } else {
                0
            };
            let dist_sq = dx * dx + dy * dy;
            if dist_sq <= 225 {
                let is_border = !(3..61).contains(&x) || !(3..61).contains(&y) || dist_sq >= 196;
                set_px(x, y, if is_border { border } else { bg });
            }
        }
    }

    // Left & right vertical stems of M
    for y in 16..=41 {
        for x in 15..=21 {
            set_px(x, y, cream);
        }
        for x in 42..=48 {
            set_px(x, y, cream);
        }
    }

    // Left & right rounded top shoulders
    for y in 12..=19 {
        for x in 14..=22 {
            let dx = x as f32 - 18.0;
            let dy = y as f32 - 16.0;
            if dx * dx + dy * dy <= 12.25 {
                set_px(x, y, cream);
            }
        }
        for x in 41..=49 {
            let dx = x as f32 - 45.0;
            let dy = y as f32 - 16.0;
            if dx * dx + dy * dy <= 12.25 {
                set_px(x, y, cream);
            }
        }
    }

    // Left & right diagonals meeting at center (31.5, 33)
    for y in 16..=36 {
        let t = (y - 16) as f32 / 18.0;
        let lx = 18.0 + t * 13.5;
        let rx = 45.0 - t * 13.5;
        for x in (lx - 3.2).max(15.0) as usize..=(lx + 3.2).min(35.0) as usize {
            set_px(x, y, shade);
        }
        for x in (rx - 3.2).max(28.0) as usize..=(rx + 3.2).min(48.0) as usize {
            set_px(x, y, cream);
        }
    }

    // Left leg: ferrule & crimson eraser
    for y in 42..=45 {
        for x in 15..=21 {
            set_px(x, y, ferrule);
        }
    }
    for y in 46..=51 {
        for x in 15..=21 {
            if y == 51 && (x == 15 || x == 21) {
                continue;
            }
            set_px(x, y, crimson);
        }
    }

    // Right leg: sharpened wood cone + graphite tip
    for y in 42..=51 {
        let half_w = 3.5 * (1.0 - (y - 42) as f32 / 9.5);
        let x0 = (45.0 - half_w).round() as usize;
        let x1 = (45.0 + half_w).round() as usize;
        let color = if y >= 48 { graphite } else { wood };
        for x in x0..=x1 {
            set_px(x, y, color);
        }
    }

    egui::IconData {
        rgba,
        width: W as u32,
        height: H as u32,
    }
}
