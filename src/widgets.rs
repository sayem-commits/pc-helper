use crate::theme::*;
use eframe::egui::{
    self, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke,
};

pub fn card(
    ui: &mut egui::Ui,
    colors: Palette,
    content: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::none()
        .fill(colors.card)
        .stroke(Stroke::new(1.0, colors.border))
        .rounding(15.0)
        .inner_margin(18.0)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            content(ui);
        });
}

pub fn card_title(ui: &mut egui::Ui, title: &str, colors: Palette) {
    ui.label(
        RichText::new(title)
            .size(17.0)
            .strong()
            .color(colors.text),
    );

    ui.add_space(12.0);
}

pub fn section_label(ui: &mut egui::Ui, label: &str, colors: Palette) {
    ui.label(
        RichText::new(label)
            .size(11.0)
            .strong()
            .color(colors.secondary),
    );

    ui.add_space(5.0);
}

pub fn navigation_button(
    ui: &mut egui::Ui,
    text: &str,
    selected: bool,
    colors: Palette,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 36.0),
        Sense::click(),
    );

    let background = if selected {
        BLUE
    } else if response.hovered() {
        colors.hover
    } else {
        Color32::TRANSPARENT
    };

    ui.painter().rect_filled(rect, 9.0, background);

    let text_color = if selected {
        Color32::WHITE
    } else {
        colors.text
    };

    ui.painter().text(
        Pos2::new(rect.left() + 13.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        FontId::proportional(14.0),
        text_color,
    );

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    response.clicked()
}

pub fn window_button(
    ui: &mut egui::Ui,
    color: Color32,
    tooltip: &str,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(14.0, 18.0),
        Sense::click(),
    );

    let center = rect.center();

    ui.painter().circle_filled(center, 6.5, color);

    if response.hovered() {
        let stroke = Stroke::new(1.3, Color32::from_black_alpha(180));

        match tooltip {
            "Close" => {
                ui.painter().line_segment(
                    [
                        center + egui::vec2(-2.5, -2.5),
                        center + egui::vec2(2.5, 2.5),
                    ],
                    stroke,
                );

                ui.painter().line_segment(
                    [
                        center + egui::vec2(2.5, -2.5),
                        center + egui::vec2(-2.5, 2.5),
                    ],
                    stroke,
                );
            }

            "Minimize" => {
                ui.painter().line_segment(
                    [
                        center + egui::vec2(-3.0, 0.0),
                        center + egui::vec2(3.0, 0.0),
                    ],
                    stroke,
                );
            }

            _ => {
                ui.painter().rect_stroke(
                    Rect::from_center_size(
                        center,
                        egui::vec2(5.0, 5.0),
                    ),
                    1.0,
                    stroke,
                );
            }
        }

        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    response.on_hover_text(tooltip).clicked()
}

pub fn status_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(10.0, 14.0),
        Sense::hover(),
    );

    ui.painter().circle_filled(rect.center(), 4.0, color);
}

pub fn metric_card(
    ui: &mut egui::Ui,
    title: &str,
    value: &str,
    subtitle: &str,
    usage: f32,
    color: Color32,
    colors: Palette,
) {
    card(ui, colors, |ui| {
        ui.set_min_height(123.0);

        ui.horizontal(|ui| {
            status_dot(ui, color);

            ui.label(
                RichText::new(title)
                    .size(15.0)
                    .strong()
                    .color(colors.text),
            );
        });

        ui.add_space(5.0);

        ui.label(
            RichText::new(value)
                .size(31.0)
                .strong()
                .color(colors.text),
        );

        ui.label(
            RichText::new(subtitle)
                .size(12.0)
                .color(colors.secondary),
        );

        ui.add_space(7.0);

        progress_bar(
            ui,
            usage,
            ui.available_width(),
            color,
            colors,
        );
    });
}

pub fn progress_bar(
    ui: &mut egui::Ui,
    percentage: f32,
    width: f32,
    color: Color32,
    colors: Palette,
) {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width.max(1.0), 8.0),
        Sense::hover(),
    );

    ui.painter().rect_filled(
        rect,
        5.0,
        colors.progress_background,
    );

    let fraction = (percentage / 100.0).clamp(0.0, 1.0);

    if fraction > 0.0 {
        let filled = Rect::from_min_size(
            rect.min,
            egui::vec2(rect.width() * fraction, rect.height()),
        );

        ui.painter().rect_filled(filled, 5.0, color);
    }

    response.on_hover_text(format!("{:.2}%", percentage));
}

pub fn info_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    colors: Palette,
) {
    let width = ui.available_width();

    ui.horizontal(|ui| {
        ui.add_sized(
            [width * 0.35, 23.0],
            egui::Label::new(
                RichText::new(label)
                    .size(13.0)
                    .color(colors.secondary),
            ),
        );

        ui.add(
            egui::Label::new(
                RichText::new(value)
                    .size(14.0)
                    .color(colors.text),
            )
            .wrap(),
        );
    });
}

pub fn chart_card(
    ui: &mut egui::Ui,
    title: &str,
    history: &[f32],
    maximum: f32,
    color: Color32,
    colors: Palette,
) {
    card(ui, colors, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(title)
                    .size(16.0)
                    .strong()
                    .color(colors.text),
            );

            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} samples",
                            history.len()
                        ))
                        .size(11.0)
                        .color(colors.secondary),
                    );
                },
            );
        });

        ui.add_space(10.0);

        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 130.0),
            Sense::hover(),
        );

        let painter = ui.painter_at(rect);

        for i in 0..=4 {
            let y = rect.top() + rect.height() * i as f32 / 4.0;

            painter.line_segment(
                [
                    Pos2::new(rect.left(), y),
                    Pos2::new(rect.right(), y),
                ],
                Stroke::new(1.0, colors.border),
            );
        }

        for i in 0..=6 {
            let x = rect.left() + rect.width() * i as f32 / 6.0;

            painter.line_segment(
                [
                    Pos2::new(x, rect.top()),
                    Pos2::new(x, rect.bottom()),
                ],
                Stroke::new(0.5, colors.border),
            );
        }

        if history.is_empty() {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Collecting data...",
                FontId::proportional(13.0),
                colors.secondary,
            );

            return;
        }

        let maximum = maximum.max(1.0);

        let count = history.len();
        let capacity = 60_usize;

        let points: Vec<Pos2> = history
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let offset = capacity.saturating_sub(count);

                let x = rect.left()
                    + (index + offset) as f32
                        / (capacity - 1) as f32
                        * rect.width();

                let y = rect.bottom()
                    - (value / maximum).clamp(0.0, 1.0)
                        * rect.height();

                Pos2::new(x, y)
            })
            .collect();

        for pair in points.windows(2) {
            let a = pair[0];
            let b = pair[1];

            painter.add(egui::Shape::convex_polygon(
                vec![
                    a,
                    b,
                    Pos2::new(b.x, rect.bottom()),
                    Pos2::new(a.x, rect.bottom()),
                ],
                color.gamma_multiply(0.15),
                Stroke::NONE,
            ));

            painter.line_segment(
                [a, b],
                Stroke::new(2.3, color),
            );
        }

        if let Some(last) = points.last() {
            painter.circle_filled(*last, 3.5, color);
        }

        ui.add_space(6.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("History")
                    .size(11.0)
                    .color(colors.secondary),
            );

            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    ui.label(
                        RichText::new("Now")
                            .size(11.0)
                            .color(colors.secondary),
                    );
                },
            );
        });
    });
}

pub fn computer_icon(ui: &mut egui::Ui, colors: Palette) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(125.0, 100.0),
        Sense::hover(),
    );

    let painter = ui.painter();

    let screen = Rect::from_min_size(
        rect.min,
        egui::vec2(125.0, 77.0),
    );

    painter.rect_filled(
        screen,
        9.0,
        Color32::from_rgb(140, 145, 155),
    );

    let display = screen.shrink(5.0);

    painter.rect_filled(
        display,
        6.0,
        Color32::from_rgb(20, 72, 155),
    );

    painter.circle_filled(
        display.center() + egui::vec2(19.0, -4.0),
        25.0,
        BLUE,
    );

    painter.circle_filled(
        display.center() + egui::vec2(-18.0, 5.0),
        23.0,
        PURPLE,
    );

    let stand = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + 84.0),
        egui::vec2(15.0, 15.0),
    );

    painter.rect_filled(stand, 2.0, colors.secondary);

    let base = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + 93.0),
        egui::vec2(53.0, 5.0),
    );

    painter.rect_filled(base, 3.0, colors.secondary);
}

pub fn format_bytes(bytes: u64) -> String {
    let units = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];

    let mut value = bytes as f64;
    let mut index = 0;

    while value >= 1024.0 && index < units.len() - 1 {
        value /= 1024.0;
        index += 1;
    }

    if index == 0 {
        format!("{} {}", bytes, units[index])
    } else {
        format!("{:.2} {}", value, units[index])
    }
}

pub fn format_speed(bytes_per_second: f64) -> String {
    format!("{}/s", format_bytes(bytes_per_second.max(0.0) as u64))
}

pub fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;

    if days > 0 {
        format!("{}d {}h {}m {}s", days, hours, minutes, seconds)
    } else {
        format!("{}h {}m {}s", hours, minutes, seconds)
    }
}

pub fn percent(used: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (used as f64 / total as f64 * 100.0) as f32
    }
}

pub fn history_max(history: &[f32]) -> f32 {
    history
        .iter()
        .copied()
        .fold(1.0_f32, f32::max)
        * 1.1
}

pub fn relative_speed(speed: f64, history: &[f32]) -> f32 {
    (speed as f32 / history_max(history) * 100.0)
        .clamp(0.0, 100.0)
}

pub fn temperature_color(temperature: f32) -> Color32 {
    if temperature >= 90.0 {
        RED
    } else if temperature >= 75.0 {
        ORANGE
    } else if temperature >= 60.0 {
        YELLOW
    } else {
        GREEN
    }
}

pub fn temperature_status(temperature: f32) -> &'static str {
    if temperature >= 90.0 {
        "Very high temperature"
    } else if temperature >= 75.0 {
        "High temperature"
    } else if temperature >= 60.0 {
        "Warm"
    } else {
        "Cool"
    }
}
