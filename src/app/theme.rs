use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Stroke, TextStyle, Theme, vec2};

/// Colors that carry meaning, chosen to stay readable in both themes.
pub struct Palette {
    pub accent: Color32,
    pub good: Color32,
    pub caution: Color32,
    pub danger: Color32,
    pub card: Color32,
    pub border: Color32,
    control: Color32,
    control_border: Color32,
}

const DARK: Palette = Palette {
    accent: Color32::from_rgb(96, 205, 255),
    good: Color32::from_rgb(108, 203, 95),
    caution: Color32::from_rgb(252, 211, 77),
    danger: Color32::from_rgb(255, 153, 164),
    card: Color32::from_rgb(43, 43, 46),
    border: Color32::from_rgb(62, 62, 66),
    control: Color32::from_rgb(62, 62, 67),
    control_border: Color32::from_rgb(140, 140, 146),
};

const LIGHT: Palette = Palette {
    accent: Color32::from_rgb(0, 90, 158),
    good: Color32::from_rgb(15, 107, 15),
    caution: Color32::from_rgb(140, 78, 0),
    danger: Color32::from_rgb(180, 25, 30),
    card: Color32::from_rgb(255, 255, 255),
    border: Color32::from_rgb(218, 218, 222),
    control: Color32::from_rgb(236, 236, 239),
    control_border: Color32::from_rgb(125, 125, 132),
};

pub fn palette(ui: &egui::Ui) -> &'static Palette {
    if ui.visuals().dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

pub fn apply(ctx: &egui::Context) {
    for (theme, colors, background, text) in [
        (Theme::Dark, &DARK, Color32::from_rgb(30, 30, 32), 235),
        (Theme::Light, &LIGHT, Color32::from_rgb(245, 245, 247), 28),
    ] {
        ctx.style_mut_of(theme, |style| {
            style.text_styles = [
                (TextStyle::Small, FontId::proportional(12.0)),
                (TextStyle::Body, FontId::proportional(14.5)),
                (TextStyle::Button, FontId::proportional(14.5)),
                (TextStyle::Heading, FontId::proportional(24.0)),
                (TextStyle::Monospace, FontId::monospace(12.5)),
            ]
            .into();
            style.spacing.item_spacing = vec2(8.0, 8.0);
            style.spacing.button_padding = vec2(12.0, 6.0);

            let visuals = &mut style.visuals;
            visuals.panel_fill = background;
            visuals.window_fill = background;
            visuals.window_stroke = Stroke::new(1.0_f32, colors.border);
            visuals.hyperlink_color = colors.accent;
            visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, colors.border);
            visuals.widgets.noninteractive.fg_stroke =
                Stroke::new(1.0_f32, Color32::from_gray(text));
            visuals.selection.bg_fill = colors.accent.gamma_multiply(0.3);
            visuals.selection.stroke = Stroke::new(1.0_f32, colors.accent);
            visuals.widgets.inactive.weak_bg_fill = colors.control;
            visuals.widgets.inactive.bg_fill = colors.control;
            visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, colors.control_border);
            for widget in [
                &mut visuals.widgets.inactive,
                &mut visuals.widgets.hovered,
                &mut visuals.widgets.active,
                &mut visuals.widgets.open,
            ] {
                widget.corner_radius = CornerRadius::same(5);
            }
        });
    }
}

pub fn card(ui: &egui::Ui) -> egui::Frame {
    let colors = palette(ui);
    egui::Frame::new()
        .fill(colors.card)
        .stroke(Stroke::new(1.0_f32, colors.border))
        .corner_radius(8)
        .inner_margin(Margin::same(14))
}
