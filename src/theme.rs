//! The app's look: colours for light and dark, type, spacing, fonts and the
//! few painted pieces (cards, buttons, pills, icons, progress, the segmented
//! control). Everything visual that is not layout lives here, so the window
//! code in `app.rs` only says what goes where.
//!
//! The build stage owns this file: pick the app's own accent (the six
//! `accent*`/`on_accent` values in each palette), add the painted pieces the
//! app needs, and delete the ones it does not use. The contrast test at the
//! bottom must keep passing.

#![allow(dead_code)]

use crate::i18n::Lang;
use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, TextStyle, Theme, Vec2, pos2, vec2,
};

/// Corner radius of cards.
pub const CARD_RADIUS: u8 = 12;
/// Corner radius of buttons, inputs and the segmented control.
pub const CONTROL_RADIUS: u8 = 8;
/// Height of buttons and single-line controls.
pub const CONTROL_HEIGHT: f32 = 32.0;
/// Height of the main button.
pub const PRIMARY_HEIGHT: f32 = 44.0;
/// Text sizes.
pub const BODY_SIZE: f32 = 14.5;
pub const SMALL_SIZE: f32 = 12.5;
pub const TITLE_SIZE: f32 = 20.0;

/// Font family for headings and the main button. Always defined; it falls
/// back to the regular face when Segoe UI Semibold is missing.
pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn body() -> FontId {
    FontId::new(BODY_SIZE, FontFamily::Proportional)
}

pub fn small() -> FontId {
    FontId::new(SMALL_SIZE, FontFamily::Proportional)
}

pub fn title() -> FontId {
    FontId::new(TITLE_SIZE, semibold())
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Window background.
    pub bg: Color32,
    /// Cards and inputs.
    pub surface: Color32,
    /// A row under the pointer.
    pub hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    /// Fills: the main button, the selected segment, progress.
    pub accent: Color32,
    /// Accent-coloured text, dark enough to read on surfaces and on
    /// `accent_soft`.
    pub accent_text: Color32,
    /// Text on an accent fill.
    pub on_accent: Color32,
    /// Accent at low strength, for tiles, pills and highlights.
    pub accent_soft: Color32,
    /// Resting fill of secondary buttons.
    pub control: Color32,
    pub control_hover: Color32,
    /// Unchecked boxes, progress tracks and the segmented control's track.
    pub track: Color32,
    pub success: Color32,
    pub success_soft: Color32,
    pub warn: Color32,
    pub warn_soft: Color32,
    pub error: Color32,
    pub error_soft: Color32,
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

const LIGHT: Palette = Palette {
    bg: hex(0xF5F6F8),
    surface: hex(0xFFFFFF),
    hover: hex(0xFAF6F3),
    border: hex(0xE2E5EB),
    text: hex(0x1A1C22),
    muted: hex(0x5F6471),
    accent: hex(0xC2410C),
    accent_text: hex(0x9A3412),
    on_accent: hex(0xFFFFFF),
    accent_soft: hex(0xFDEDE3),
    control: hex(0xFFFFFF),
    control_hover: hex(0xEFF1F5),
    track: hex(0xE9EBF0),
    success: hex(0x17794A),
    success_soft: hex(0xE5F4EC),
    warn: hex(0x8F5600),
    warn_soft: hex(0xFBF0DC),
    error: hex(0xC0302E),
    error_soft: hex(0xFCEBEA),
};

const DARK: Palette = Palette {
    bg: hex(0x121318),
    surface: hex(0x1B1D24),
    hover: hex(0x22252E),
    border: hex(0x2C2F3A),
    text: hex(0xEAECF1),
    muted: hex(0x989DAB),
    accent: hex(0xFB8C4A),
    accent_text: hex(0xFDB287),
    on_accent: hex(0x1C1008),
    accent_soft: hex(0x3A2417),
    control: hex(0x23262F),
    control_hover: hex(0x2C303B),
    track: hex(0x2E313C),
    success: hex(0x5CCB8F),
    success_soft: hex(0x1B3328),
    warn: hex(0xE5AE55),
    warn_soft: hex(0x3A2E19),
    error: hex(0xFF8A85),
    error_soft: hex(0x3E2226),
};

pub fn palette(ctx: &egui::Context) -> Palette {
    match ctx.theme() {
        Theme::Dark => DARK,
        Theme::Light => LIGHT,
    }
}

fn visuals(p: Palette, mut v: egui::Visuals) -> egui::Visuals {
    let radius = CornerRadius::same(CONTROL_RADIUS);
    v.panel_fill = p.bg;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_corner_radius = CornerRadius::same(CARD_RADIUS);
    v.menu_corner_radius = CornerRadius::same(CONTROL_RADIUS);
    v.extreme_bg_color = p.surface;
    v.faint_bg_color = p.bg;
    v.hyperlink_color = p.accent_text;
    v.warn_fg_color = p.warn;
    v.error_fg_color = p.error;
    v.selection.bg_fill = p.accent;
    v.selection.stroke = Stroke::new(1.0, p.on_accent);
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.surface;
    w.noninteractive.weak_bg_fill = p.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = radius;

    w.inactive.bg_fill = p.track;
    w.inactive.weak_bg_fill = p.control;
    w.inactive.bg_stroke = Stroke::new(1.0, p.border);
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.corner_radius = radius;

    w.hovered.bg_fill = p.control_hover;
    w.hovered.weak_bg_fill = p.control_hover;
    w.hovered.bg_stroke = Stroke::new(1.0, p.accent);
    w.hovered.fg_stroke = Stroke::new(1.5, p.text);
    w.hovered.corner_radius = radius;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = p.accent_soft;
    w.active.weak_bg_fill = p.accent_soft;
    w.active.bg_stroke = Stroke::new(1.0, p.accent);
    w.active.fg_stroke = Stroke::new(1.5, p.text);
    w.active.corner_radius = radius;
    w.active.expansion = 0.0;

    w.open.bg_fill = p.control_hover;
    w.open.weak_bg_fill = p.control_hover;
    w.open.bg_stroke = Stroke::new(1.0, p.accent);
    w.open.fg_stroke = Stroke::new(1.0, p.text);
    w.open.corner_radius = radius;
    v
}

/// Colours, type sizes and spacing. Call once at start.
pub fn apply(ctx: &egui::Context) {
    ctx.set_visuals_of(Theme::Light, visuals(LIGHT, egui::Visuals::light()));
    ctx.set_visuals_of(Theme::Dark, visuals(DARK, egui::Visuals::dark()));
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
        style.spacing.interact_size.y = CONTROL_HEIGHT;
        style.spacing.slider_width = 150.0;
        style.spacing.icon_width = 18.0;
        style.spacing.combo_width = 110.0;
        for (text_style, size) in [
            (TextStyle::Body, BODY_SIZE),
            (TextStyle::Button, BODY_SIZE),
            (TextStyle::Small, 12.0),
            (TextStyle::Heading, TITLE_SIZE),
        ] {
            style
                .text_styles
                .insert(text_style, FontId::new(size, FontFamily::Proportional));
        }
    });
}

/// Uses Windows' Segoe UI for the interface, so the app looks at home, and
/// adds Windows' East Asian fonts for the display language and Windows'
/// language (so file names in the user's script show too). egui's built-in
/// fonts stay as the fallback and supply the symbols.
pub fn install_fonts(ctx: &egui::Context, languages: &[Lang]) {
    let fonts_dir = PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into()))
        .join("Fonts");
    let mut fonts = egui::FontDefinitions::default();
    let add = |fonts: &mut egui::FontDefinitions, file: &str, shift: f32| -> bool {
        if fonts.font_data.contains_key(file) {
            return true;
        }
        let Ok(bytes) = std::fs::read(fonts_dir.join(file)) else {
            return false;
        };
        let data = egui::FontData::from_owned(bytes).tweak(egui::FontTweak {
            y_offset_factor: shift,
            ..Default::default()
        });
        fonts.font_data.insert(file.to_owned(), Arc::new(data));
        true
    };

    let proportional = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut regular = proportional.clone();
    if add(&mut fonts, "segoeui.ttf", 0.0) {
        regular.insert(0, "segoeui.ttf".to_owned());
    }
    let mut strong = regular.clone();
    if add(&mut fonts, "seguisb.ttf", 0.0) {
        strong.insert(0, "seguisb.ttf".to_owned());
    }
    for lang in languages {
        // The shift puts mixed text ("3枚", "IMG_1.jpg") on one baseline:
        // some of these fonts sit higher on the line than the Latin font.
        let found = lang
            .system_fonts()
            .iter()
            .find(|(file, shift)| add(&mut fonts, file, *shift));
        if let Some((file, _)) = found {
            for list in [&mut regular, &mut strong] {
                if !list.iter().any(|name| name == file) {
                    list.push((*file).to_owned());
                }
            }
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .push((*file).to_owned());
        }
    }
    fonts.families.insert(FontFamily::Proportional, regular);
    fonts.families.insert(semibold(), strong);
    ctx.set_fonts(fonts);
}

/// A rounded panel that groups related things.
pub fn card(p: Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CARD_RADIUS)
        .inner_margin(egui::Margin::symmetric(16, 12))
}

/// A card filling the width, with controls 8 px apart inside it.
pub fn card_ui<R>(ui: &mut egui::Ui, p: Palette, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    card(p)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            add(ui)
        })
        .inner
}

/// The title of a card, as plain text.
pub fn card_title(text: &str, p: Palette) -> egui::RichText {
    egui::RichText::new(text).family(semibold()).size(BODY_SIZE).color(p.text)
}

/// A small heading above a group of controls.
pub fn section_label(ui: &mut egui::Ui, text: &str, p: Palette) {
    ui.label(
        egui::RichText::new(text)
            .family(semibold())
            .size(SMALL_SIZE)
            .color(p.muted),
    );
}

/// The one filled button on the screen: the thing to press next.
pub fn primary_button<'a>(p: Palette, text: impl Into<String>, enabled: bool, width: f32) -> egui::Button<'a> {
    let label = egui::RichText::new(text)
        .family(semibold())
        .size(15.5)
        .color(if enabled { p.on_accent } else { p.muted });
    egui::Button::new(label)
        .fill(if enabled { p.accent } else { p.track })
        .stroke(Stroke::NONE)
        .corner_radius(10)
        .min_size(Vec2::new(width, PRIMARY_HEIGHT))
}

/// A quiet bordered button for everything that is not the next step.
pub fn secondary_button<'a>(p: Palette, text: impl Into<String>) -> egui::Button<'a> {
    egui::Button::new(egui::RichText::new(text).color(p.text))
        .fill(p.control)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CONTROL_RADIUS)
        .min_size(Vec2::new(0.0, CONTROL_HEIGHT))
}

/// A one-line text cut to `width` with an ellipsis.
pub fn truncated(
    painter: &egui::Painter,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(1.0));
    painter.layout_job(job)
}

/// A small rounded label such as a status, laid out like a widget.
pub fn pill(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) -> egui::Response {
    let max = ui.available_width().max(40.0);
    let galley = truncated(ui.painter(), text, FontId::new(12.0, semibold()), fg, max - 20.0);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 20.0, 24.0), Sense::hover());
    ui.painter().rect_filled(rect, 12, bg);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, fg);
    response
}

/// Icons drawn with lines, so they never depend on a font having a glyph.
/// Never put emoji or symbol characters in labels: draw the icon here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Close,
    Play,
    Stop,
    Plus,
    Folder,
    Retry,
    /// A target with a cross: pick a point on screen.
    Crosshair,
    Up,
    Down,
    ChevronRight,
    ChevronDown,
    /// A circled "i" for notes.
    Info,
    /// A mouse pointer arrow.
    Cursor,
    /// A keyboard key.
    Key,
}

pub fn paint_icon(painter: &egui::Painter, centre: Pos2, icon: Icon, color: Color32) {
    let stroke = Stroke::new(1.6, color);
    let c = centre;
    match icon {
        Icon::Close => {
            let d = 4.5;
            painter.line_segment([c + vec2(-d, -d), c + vec2(d, d)], stroke);
            painter.line_segment([c + vec2(d, -d), c + vec2(-d, d)], stroke);
        }
        Icon::Play => {
            let points = vec![c + vec2(-3.5, -5.5), c + vec2(5.5, 0.0), c + vec2(-3.5, 5.5)];
            painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
        }
        Icon::Stop => {
            painter.rect_filled(Rect::from_center_size(c, vec2(10.0, 10.0)), 2, color);
        }
        Icon::Plus => {
            let d = 5.0;
            painter.line_segment([c + vec2(-d, 0.0), c + vec2(d, 0.0)], stroke);
            painter.line_segment([c + vec2(0.0, -d), c + vec2(0.0, d)], stroke);
        }
        Icon::Folder => {
            let body = Rect::from_center_size(c + vec2(0.0, 1.0), vec2(14.0, 10.0));
            painter.rect_stroke(body, 2, stroke, StrokeKind::Middle);
            let tab = [
                body.left_top(),
                body.left_top() + vec2(0.0, -2.5),
                body.left_top() + vec2(5.0, -2.5),
                body.left_top() + vec2(6.5, 0.0),
            ];
            painter.add(Shape::line(tab.to_vec(), stroke));
        }
        Icon::Retry => {
            // Three quarters of a circle with an arrow head at its end.
            let r = 5.5;
            let points: Vec<Pos2> = (0..=18)
                .map(|i| {
                    let a = -0.4 + i as f32 / 18.0 * std::f32::consts::PI * 1.6;
                    c + vec2(a.cos() * r, a.sin() * r)
                })
                .collect();
            let end = c + vec2((-0.4f32).cos() * r, (-0.4f32).sin() * r);
            painter.add(Shape::line(points, stroke));
            painter.line_segment([end, end + vec2(-0.5, -4.0)], stroke);
            painter.line_segment([end, end + vec2(-4.0, 0.5)], stroke);
        }
        Icon::Crosshair => {
            painter.circle_stroke(c, 5.0, stroke);
            for (a, b) in [
                (vec2(0.0, -8.0), vec2(0.0, -3.0)),
                (vec2(0.0, 3.0), vec2(0.0, 8.0)),
                (vec2(-8.0, 0.0), vec2(-3.0, 0.0)),
                (vec2(3.0, 0.0), vec2(8.0, 0.0)),
            ] {
                painter.line_segment([c + a, c + b], stroke);
            }
        }
        Icon::Up | Icon::Down | Icon::ChevronRight | Icon::ChevronDown => {
            let (a, b, tip) = match icon {
                Icon::Up => (vec2(-4.5, 2.5), vec2(4.5, 2.5), vec2(0.0, -2.5)),
                Icon::Down => (vec2(-4.5, -2.5), vec2(4.5, -2.5), vec2(0.0, 2.5)),
                Icon::ChevronRight => (vec2(-2.0, -4.5), vec2(-2.0, 4.5), vec2(2.5, 0.0)),
                _ => (vec2(-4.5, -2.0), vec2(4.5, -2.0), vec2(0.0, 2.5)),
            };
            painter.add(Shape::line(vec![c + a, c + tip, c + b], stroke));
        }
        Icon::Info => {
            painter.circle_stroke(c, 7.0, stroke);
            painter.circle_filled(c + vec2(0.0, -3.2), 1.1, color);
            painter.line_segment([c + vec2(0.0, -0.8), c + vec2(0.0, 3.8)], stroke);
        }
        Icon::Cursor => {
            let o = c + vec2(-4.0, -6.5);
            let points = [
                vec2(0.0, 0.0),
                vec2(0.0, 12.0),
                vec2(3.0, 9.0),
                vec2(5.2, 13.5),
                vec2(7.0, 12.6),
                vec2(4.9, 8.3),
                vec2(9.0, 8.3),
            ];
            let mut line: Vec<Pos2> = points.iter().map(|v| o + *v).collect();
            line.push(o);
            painter.add(Shape::line(line, Stroke::new(1.4, color)));
        }
        Icon::Key => {
            let cap = Rect::from_center_size(c, vec2(13.0, 12.0));
            painter.rect_stroke(cap, 2.5, stroke, StrokeKind::Middle);
            painter.line_segment([c + vec2(-3.0, 2.5), c + vec2(3.0, 2.5)], stroke);
        }
    }
}

/// Width of the label column in a form row.
pub const LABEL_WIDTH: f32 = 124.0;
/// Width of the slot before an input that holds a switch or a short word.
pub const LEAD_WIDTH: f32 = 40.0;
/// Width of a number input.
pub const NUMBER_WIDTH: f32 = 72.0;

/// A form row: a muted label in a fixed column, then the controls.
pub fn row<R>(ui: &mut egui::Ui, label: &str, p: Palette, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(LABEL_WIDTH, CONTROL_HEIGHT), Sense::hover());
        // A long translation drops to a smaller size on two lines.
        let room = LABEL_WIDTH - 8.0;
        let one_line = ui.painter().layout_no_wrap(label.to_owned(), body(), p.muted);
        let galley = if one_line.size().x <= room {
            one_line
        } else {
            let mut job = egui::text::LayoutJob::simple(label.to_owned(), FontId::new(12.5, FontFamily::Proportional), p.muted, room);
            job.wrap.max_rows = 2;
            ui.painter().layout_job(job)
        };
        ui.painter()
            .galley(pos2(rect.left(), rect.center().y - galley.size().y / 2.0), galley, p.muted);
        add(ui)
    })
    .inner
}

/// A number box with its unit right after it.
pub fn number<N: egui::emath::Numeric>(
    ui: &mut egui::Ui,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    speed: f64,
    unit: &str,
    p: Palette,
) -> egui::Response {
    let response = ui.add_sized(
        [NUMBER_WIDTH, CONTROL_HEIGHT],
        egui::DragValue::new(value).range(range).speed(speed).max_decimals(2),
    );
    if !unit.is_empty() {
        unit_label(ui, unit, p);
    }
    response
}

/// Muted text that sits next to an input, such as a unit.
pub fn unit_label(ui: &mut egui::Ui, text: &str, p: Palette) {
    ui.label(egui::RichText::new(text).color(p.muted));
}

/// Muted small text, for the odd line that needs explaining.
pub fn note(ui: &mut egui::Ui, text: &str, p: Palette) {
    ui.label(egui::RichText::new(text).font(small()).color(p.muted));
}

/// A note with an icon in front, wrapped to the width.
pub fn icon_note(ui: &mut egui::Ui, icon: Icon, text: &str, color: Color32, p: Palette) {
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
        paint_icon(ui.painter(), rect.center(), icon, color);
        ui.add(egui::Label::new(egui::RichText::new(text).font(small()).color(p.muted)).wrap());
    });
}

/// Page tabs: plain words, the current one in full colour and underlined
/// with the accent. Returns the newly chosen index, if any.
pub fn tabs(ui: &mut egui::Ui, labels: &[&str], selected: usize, p: Palette) -> Option<usize> {
    let height = 34.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().line_segment(
        [pos2(rect.left(), rect.bottom() - 0.5), pos2(rect.right(), rect.bottom() - 0.5)],
        Stroke::new(1.0, p.border),
    );
    let mut x = rect.left();
    let mut chosen = None;
    for (i, label) in labels.iter().enumerate() {
        let on = i == selected;
        let font = FontId::new(14.5, semibold());
        let probe = ui.painter().layout_no_wrap(label.to_string(), font.clone(), p.text);
        let cell = Rect::from_min_size(pos2(x, rect.top()), vec2(probe.size().x, height));
        let response = ui.interact(cell.expand2(vec2(10.0, 0.0)), ui.id().with(("tab", i)), Sense::click());
        if response.clicked() && !on {
            chosen = Some(i);
        }
        let fg = if on || response.hovered() { p.text } else { p.muted };
        let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
        ui.painter()
            .galley(pos2(cell.left(), cell.center().y - galley.size().y / 2.0 - 2.0), galley, fg);
        if on {
            let bar = Rect::from_min_max(pos2(cell.left(), rect.bottom() - 2.5), pos2(cell.right(), rect.bottom()));
            ui.painter().rect_filled(bar, 1, p.accent);
        }
        let _ = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        x = cell.right() + 28.0;
    }
    chosen
}

/// Width for a track of choices: `min`, or more when a long translation
/// needs it.
pub fn choice_width(ui: &egui::Ui, labels: &[&str], min: f32) -> f32 {
    let need: f32 = labels
        .iter()
        .map(|l| ui.painter().layout_no_wrap((*l).to_owned(), FontId::new(13.5, semibold()), Color32::WHITE).size().x + 16.0)
        .sum();
    min.max(need + 6.0)
}

/// Where each choice sits on a track: (offset, width). Equal cells, unless a
/// long translation would be cut off in one, then cells follow their text.
fn cell_spans(ui: &egui::Ui, labels: &[&str], total: f32) -> Vec<(f32, f32)> {
    let n = labels.len().max(1);
    let equal = total / n as f32;
    let wanted: Vec<f32> = labels
        .iter()
        .map(|l| ui.painter().layout_no_wrap((*l).to_owned(), FontId::new(13.5, semibold()), Color32::WHITE).size().x + 16.0)
        .collect();
    let sum: f32 = wanted.iter().sum();
    let widths: Vec<f32> = if wanted.iter().any(|w| *w > equal) && sum <= total {
        let extra = (total - sum) / n as f32;
        wanted.iter().map(|w| w + extra).collect()
    } else {
        vec![equal; n]
    };
    let mut left = 0.0;
    widths
        .into_iter()
        .map(|w| {
            let span = (left, w);
            left += w;
            span
        })
        .collect()
}

/// A quiet segmented choice for settings inside a card: the chosen option
/// is a raised white chip with accent text, so the screen keeps one filled
/// button. Returns the newly chosen index, if any.
pub fn choice(ui: &mut egui::Ui, id: egui::Id, labels: &[&str], selected: usize, width: f32, p: Palette) -> Option<usize> {
    let (rect, _) = ui.allocate_exact_size(vec2(width, CONTROL_HEIGHT), Sense::hover());
    ui.painter().rect_filled(rect, CONTROL_RADIUS, p.track);
    let inner = rect.shrink(3.0);
    let cells = cell_spans(ui, labels, inner.width());
    let slide = ui.ctx().animate_value_with_time(id, selected as f32, 0.12);
    let (from, to) = (slide.floor().max(0.0) as usize, slide.ceil().max(0.0) as usize);
    let (from, to) = (from.min(cells.len() - 1), to.min(cells.len() - 1));
    let frac = slide - slide.floor();
    let knob_left = cells[from].0 + (cells[to].0 - cells[from].0) * frac;
    let knob_w = cells[from].1 + (cells[to].1 - cells[from].1) * frac;
    let knob = Rect::from_min_size(pos2(inner.left() + knob_left, inner.top()), vec2(knob_w, inner.height()));
    ui.painter().rect_filled(knob, CONTROL_RADIUS - 2, p.control);
    ui.painter()
        .rect_stroke(knob, CONTROL_RADIUS - 2, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let mut chosen = None;
    for (i, label) in labels.iter().enumerate() {
        let (left, width) = cells[i];
        let cell = Rect::from_min_size(pos2(inner.left() + left, inner.top()), vec2(width, inner.height()));
        let response = ui.interact(cell, id.with(i), Sense::click());
        if response.clicked() && i != selected {
            chosen = Some(i);
        }
        let on = i == selected;
        let fg = if on { p.accent_text } else if response.hovered() { p.text } else { p.muted };
        let font = if on { FontId::new(13.5, semibold()) } else { FontId::new(13.5, FontFamily::Proportional) };
        let galley = truncated(ui.painter(), label, font, fg, cell.width() - 8.0);
        ui.painter().galley(cell.center() - galley.size() / 2.0, galley, fg);
        let _ = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    chosen
}

/// A key shown as a keycap; clicking it starts a rebind. While `capturing`
/// it shows `capture_text` on the accent tint.
pub fn keycap(ui: &mut egui::Ui, text: &str, capturing: bool, p: Palette) -> egui::Response {
    let font = FontId::new(13.5, semibold());
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, p.text);
    let size = vec2((galley.size().x + 24.0).max(56.0), CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let (fill, edge, fg) = if capturing {
        (p.accent_soft, p.accent, p.accent_text)
    } else if response.hovered() {
        (p.control_hover, p.accent, p.text)
    } else {
        (p.control, p.border, p.text)
    };
    let body = Rect::from_min_max(rect.min, rect.max - vec2(0.0, 2.0));
    ui.painter().rect_filled(rect, CONTROL_RADIUS, edge);
    ui.painter().rect_filled(body, CONTROL_RADIUS, fill);
    ui.painter()
        .rect_stroke(body, CONTROL_RADIUS, Stroke::new(1.0, edge), StrokeKind::Inside);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::new(13.5, semibold()), fg);
    ui.painter().galley(body.center() - galley.size() / 2.0, galley, fg);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A text link in a given font, in the accent colour (src/rate.rs).
pub fn link(ui: &mut egui::Ui, text: &str, font: FontId) -> egui::Response {
    let p = palette(ui.ctx());
    let response = ui.add(
        egui::Label::new(egui::RichText::new(text).font(font).color(p.accent_text)).sense(Sense::click()),
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A text link in the accent colour.
pub fn accent_link(ui: &mut egui::Ui, text: &str, p: Palette) -> egui::Response {
    let response = ui.add(
        egui::Label::new(egui::RichText::new(text).color(p.accent_text)).sense(Sense::click()),
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A secondary button with a line icon before its text.
pub fn icon_text_button(ui: &mut egui::Ui, icon: Icon, text: &str, p: Palette) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), body(), p.text);
    let size = vec2(galley.size().x + 44.0, CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    let hovered = response.hovered() && enabled;
    ui.painter()
        .rect_filled(rect, CONTROL_RADIUS, if hovered { p.control_hover } else { p.control });
    ui.painter().rect_stroke(
        rect,
        CONTROL_RADIUS,
        Stroke::new(1.0, if hovered { p.accent } else { p.border }),
        StrokeKind::Inside,
    );
    let fg = if enabled { p.text } else { p.muted };
    paint_icon(ui.painter(), pos2(rect.left() + 20.0, rect.center().y), icon, if enabled { p.accent_text } else { p.muted });
    let galley = ui.painter().layout_no_wrap(text.to_owned(), body(), fg);
    ui.painter()
        .galley(pos2(rect.left() + 34.0, rect.center().y - galley.size().y / 2.0), galley, fg);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The clickable header of a card whose body can be hidden: a chevron, the
/// label, and a muted one-line summary of what is inside.
pub fn disclosure(ui: &mut egui::Ui, label: &str, summary: &str, open: bool, p: Palette) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
    let chevron = if open { Icon::ChevronDown } else { Icon::ChevronRight };
    let color = if response.hovered() { p.text } else { p.muted };
    paint_icon(ui.painter(), pos2(rect.left() + 6.0, rect.center().y), chevron, color);
    let title = ui.painter().layout_no_wrap(label.to_owned(), FontId::new(14.0, semibold()), p.text);
    let title_w = title.size().x;
    ui.painter()
        .galley(pos2(rect.left() + 20.0, rect.center().y - title.size().y / 2.0), title, p.text);
    let left = rect.left() + 20.0 + title_w + 12.0;
    let summary = truncated(ui.painter(), summary, small(), p.muted, rect.right() - left);
    ui.painter()
        .galley(pos2(rect.right() - summary.size().x, rect.center().y - summary.size().y / 2.0), summary, p.muted);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A round number badge, for the steps of a sequence.
pub fn badge(ui: &mut egui::Ui, n: usize, p: Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(24.0, CONTROL_HEIGHT), Sense::hover());
    ui.painter().circle_filled(rect.center(), 12.0, p.accent_soft);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        n.to_string(),
        FontId::new(12.5, semibold()),
        p.accent_text,
    );
}

/// A thin rule between rows inside a card.
pub fn rule(ui: &mut egui::Ui, p: Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, p.border);
}

/// Drawings for empty states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motif {
    /// Three numbered targets joined by a dashed path that loops back.
    Sequence,
    /// A short stack of cards with a keycap on top.
    Profiles,
}

pub fn motif(ui: &mut egui::Ui, motif: Motif, p: Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 72.0), Sense::hover());
    let painter = ui.painter();
    let c = rect.center();
    let line = Stroke::new(1.5, p.muted.gamma_multiply(0.6));
    match motif {
        Motif::Sequence => {
            let points = [c + vec2(-64.0, 10.0), c + vec2(0.0, -16.0), c + vec2(64.0, 10.0)];
            let path = vec![points[0], points[1], points[2]];
            painter.add(Shape::dashed_line(&path, line, 5.0, 4.0));
            // The loop back to the start.
            let back: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let t = i as f32 / 16.0;
                    let x = points[2].x + (points[0].x - points[2].x) * t;
                    let y = points[2].y + 16.0 + (t * std::f32::consts::PI).sin() * 10.0;
                    pos2(x, y)
                })
                .collect();
            painter.add(Shape::dashed_line(&back, line, 5.0, 4.0));
            for (i, pt) in points.iter().enumerate() {
                painter.circle_filled(*pt, 13.0, p.surface);
                painter.circle_stroke(*pt, 13.0, Stroke::new(1.5, p.accent));
                painter.text(*pt, egui::Align2::CENTER_CENTER, (i + 1).to_string(), FontId::new(12.5, semibold()), p.accent_text);
            }
            paint_icon(painter, points[1] + vec2(16.0, 14.0), Icon::Cursor, p.text);
        }
        Motif::Profiles => {
            for i in 0..3 {
                let off = vec2(i as f32 * 8.0 - 8.0, i as f32 * -8.0 + 8.0);
                let card = Rect::from_center_size(c + off, vec2(96.0, 48.0));
                painter.rect_filled(card, 8, p.surface);
                painter.rect_stroke(card, 8, Stroke::new(1.5, if i == 2 { p.accent } else { p.border }), StrokeKind::Middle);
            }
            let top = Rect::from_center_size(c + vec2(8.0, -8.0), vec2(96.0, 48.0));
            painter.rect_filled(
                Rect::from_min_size(top.left_top() + vec2(12.0, 14.0), vec2(44.0, 6.0)),
                3,
                p.muted.gamma_multiply(0.5),
            );
            painter.rect_filled(
                Rect::from_min_size(top.left_top() + vec2(12.0, 26.0), vec2(28.0, 6.0)),
                3,
                p.track,
            );
            let cap = Rect::from_min_size(top.right_top() + vec2(-36.0, 12.0), vec2(24.0, 22.0));
            painter.rect_filled(cap, 5, p.accent_soft);
            painter.rect_stroke(cap, 5, Stroke::new(1.5, p.accent), StrokeKind::Middle);
        }
    }
}

/// A round, borderless icon button with a soft hover disc.
pub fn icon_button(ui: &mut egui::Ui, icon: Icon, p: Palette) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
    let hot = ui
        .ctx()
        .animate_bool_with_time(response.id, response.hovered(), 0.12);
    if hot > 0.0 {
        ui.painter()
            .circle_filled(rect.center(), rect.width() / 2.0, p.track.gamma_multiply(hot));
    }
    let color = if response.hovered() { p.text } else { p.muted };
    paint_icon(ui.painter(), rect.center(), icon, color);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A rounded progress track. `None` is an unknown amount: a short segment
/// sweeps along the track instead.
pub fn progress_track(painter: &egui::Painter, rect: Rect, fraction: Option<f32>, time: f64, p: Palette) {
    let radius = rect.height() / 2.0;
    painter.rect_filled(rect, radius, p.track);
    let fill = match fraction {
        Some(f) => Rect::from_min_size(rect.min, vec2(rect.width() * f.clamp(0.0, 1.0), rect.height())),
        None => {
            let span = rect.width() * 0.3;
            let t = (time * 0.8).fract() as f32;
            let left = rect.left() - span + (rect.width() + span) * t;
            Rect::from_x_y_ranges(left.max(rect.left())..=(left + span).min(rect.right()), rect.y_range())
        }
    };
    if fill.width() > 0.5 {
        painter.rect_filled(fill, radius, p.accent);
    }
}

/// Choices side by side on one track; the chosen one is filled with the
/// accent, which slides when the choice changes. Returns the newly chosen
/// index, if any.
pub fn segmented(ui: &mut egui::Ui, id: egui::Id, labels: &[&str], selected: usize, p: Palette) -> Option<usize> {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, CONTROL_HEIGHT), Sense::hover());
    let enabled = ui.is_enabled();
    ui.painter().rect_filled(rect, CONTROL_RADIUS, p.track);
    let n = labels.len().max(1) as f32;
    let inner = rect.shrink(3.0);
    let seg_w = inner.width() / n;
    let slide = ui.ctx().animate_value_with_time(id, selected as f32, 0.15);
    let knob = Rect::from_min_size(pos2(inner.left() + seg_w * slide, inner.top()), vec2(seg_w, inner.height()));
    let knob_fill = if enabled { p.accent } else { p.muted };
    ui.painter().rect_filled(knob, CONTROL_RADIUS - 2, knob_fill);
    let mut chosen = None;
    for (i, label) in labels.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(inner.left() + seg_w * i as f32, inner.top()), vec2(seg_w, inner.height()));
        let response = ui.interact(cell, id.with(i), Sense::click());
        if response.clicked() && i != selected {
            chosen = Some(i);
        }
        let on = i == selected;
        if response.hovered() && !on {
            ui.painter().rect_filled(cell, CONTROL_RADIUS - 2, p.surface.gamma_multiply(0.7));
        }
        let fg = if on { p.on_accent } else { p.text };
        let galley = truncated(ui.painter(), label, FontId::new(13.5, semibold()), fg, cell.width() - 8.0);
        ui.painter().galley(cell.center() - galley.size() / 2.0, galley, fg);
        let _ = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    chosen
}

/// A checkbox with squarer corners than the buttons: at this size the
/// button radius would make it look like a radio button.
pub fn checkbox(ui: &mut egui::Ui, checked: &mut bool, text: impl Into<egui::WidgetText>) -> egui::Response {
    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        for state in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active] {
            state.corner_radius = CornerRadius::same(5);
        }
        ui.checkbox(checked, text)
    })
    .inner
}

/// WCAG 2 contrast ratio between two colours (1 to 21).
#[cfg(test)]
fn contrast(a: Color32, b: Color32) -> f32 {
    fn channel(c: u8) -> f32 {
        let c = c as f32 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    fn luminance(c: Color32) -> f32 {
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_of_known_pairs() {
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.01);
    }

    /// Every text colour reaches WCAG AA (4.5:1) on what it is drawn on.
    #[test]
    fn text_is_readable_in_both_palettes() {
        for (name, p) in [("light", LIGHT), ("dark", DARK)] {
            let pairs = [
                ("text/bg", p.text, p.bg),
                ("text/surface", p.text, p.surface),
                ("text/hover", p.text, p.hover),
                ("text/track", p.text, p.track),
                ("muted/bg", p.muted, p.bg),
                ("muted/surface", p.muted, p.surface),
                ("muted/hover", p.muted, p.hover),
                ("muted/track", p.muted, p.track),
                ("on_accent/accent", p.on_accent, p.accent),
                ("accent_text/surface", p.accent_text, p.surface),
                ("accent_text/accent_soft", p.accent_text, p.accent_soft),
                ("success/surface", p.success, p.surface),
                ("warn/surface", p.warn, p.surface),
                ("error/surface", p.error, p.surface),
                ("success/success_soft", p.success, p.success_soft),
                ("warn/warn_soft", p.warn, p.warn_soft),
                ("error/error_soft", p.error, p.error_soft),
                ("text/control", p.text, p.control),
            ];
            for (pair, fg, bg) in pairs {
                let ratio = contrast(fg, bg);
                assert!(ratio >= 4.5, "{name} {pair}: {ratio:.2}");
            }
        }
    }
}
