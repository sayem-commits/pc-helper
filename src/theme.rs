use eframe::egui::{self, Color32};

pub const BLUE: Color32 = Color32::from_rgb(10, 132, 255);
pub const GREEN: Color32 = Color32::from_rgb(48, 209, 88);
pub const RED: Color32 = Color32::from_rgb(255, 69, 58);
pub const YELLOW: Color32 = Color32::from_rgb(255, 214, 10);
pub const PURPLE: Color32 = Color32::from_rgb(175, 82, 222);
pub const ORANGE: Color32 = Color32::from_rgb(255, 159, 10);

#[derive(Clone, Copy)]
pub struct Palette {
    pub background: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    pub border: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub progress_background: Color32,
    pub hover: Color32,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                background: Color32::from_rgb(24, 24, 27),
                sidebar: Color32::from_rgb(32, 32, 36),
                card: Color32::from_rgb(40, 40, 45),
                border: Color32::from_rgb(55, 55, 61),
                text: Color32::from_rgb(245, 245, 247),
                secondary: Color32::from_rgb(165, 165, 175),
                progress_background: Color32::from_rgb(64, 64, 70),
                hover: Color32::from_rgb(52, 52, 58),
            }
        } else {
            Self {
                background: Color32::from_rgb(245, 245, 247),
                sidebar: Color32::from_rgb(235, 235, 240),
                card: Color32::WHITE,
                border: Color32::from_rgb(225, 225, 230),
                text: Color32::from_rgb(29, 29, 31),
                secondary: Color32::from_rgb(105, 105, 115),
                progress_background: Color32::from_rgb(230, 230, 235),
                hover: Color32::from_rgb(220, 220, 228),
            }
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, dark: bool) {
    let colors = Palette::new(dark);

    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = colors.background;
    visuals.window_fill = colors.card;
    visuals.extreme_bg_color = colors.sidebar;
    visuals.faint_bg_color = colors.hover;

    visuals.override_text_color = Some(colors.text);

    visuals.selection.bg_fill = BLUE;
    visuals.selection.stroke = egui::Stroke::new(1.0, Color32::WHITE);

    visuals.widgets.inactive.bg_fill = colors.hover;
    visuals.widgets.inactive.weak_bg_fill = colors.hover;
    visuals.widgets.inactive.rounding = egui::Rounding::same(8.0);

    visuals.widgets.hovered.bg_fill = BLUE;
    visuals.widgets.hovered.weak_bg_fill = BLUE.gamma_multiply(0.65);
    visuals.widgets.hovered.rounding = egui::Rounding::same(8.0);

    visuals.widgets.active.bg_fill = BLUE;
    visuals.widgets.active.rounding = egui::Rounding::same(8.0);

    visuals.window_rounding = egui::Rounding::same(14.0);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();

    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.spacing.interact_size = egui::vec2(40.0, 26.0);

    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::proportional(24.0),
    );

    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::proportional(14.0),
    );

    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::proportional(14.0),
    );

    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::proportional(12.0),
    );

    ctx.set_style(style);
}
