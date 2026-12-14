use crate::config::AppTheme;
use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

/// High-contrast classic workshop light palette alongside a low-glare Workshop Dark mode.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub app_bg: Color32,
    pub panel_bg: Color32,
    pub frame_blue: Color32,
    pub frame_border: Color32,
    pub banner_bg: Color32,
    pub banner_fg: Color32,
    pub banner_sub: Color32,
    pub zebra_cyan: Color32,
    pub zebra_cream: Color32,
    pub selection_bg: Color32,
    pub selection_fg: Color32,
    pub accordion_bg: Color32,
    pub accordion_open_bg: Color32,
    pub accordion_fg: Color32,
    pub button_bg: Color32,
    pub button_hover_bg: Color32,
    pub button_disabled_bg: Color32,
    pub button_border: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub text_disabled: Color32,
    pub year_blue: Color32,
    pub accent_blue: Color32,
    pub warn_bg: Color32,
    pub warn_border: Color32,
    pub warn_fg: Color32,
    pub ok_green: Color32,
    pub card_cream: Color32,
    pub badge_red: Color32,
}

impl Palette {
    pub fn for_theme(theme: AppTheme) -> Self {
        match theme {
            AppTheme::ClassicWorkshop => Self {
                app_bg: Color32::from_rgb(240, 240, 240),
                panel_bg: Color32::from_rgb(246, 248, 251),
                frame_blue: Color32::from_rgb(179, 210, 238),
                frame_border: Color32::from_rgb(122, 150, 180),
                banner_bg: Color32::from_rgb(0, 0, 128),
                banner_fg: Color32::from_rgb(255, 255, 0),
                banner_sub: Color32::from_rgb(210, 232, 255),
                zebra_cyan: Color32::from_rgb(219, 244, 255),
                zebra_cream: Color32::from_rgb(255, 255, 220),
                selection_bg: Color32::from_rgb(35, 128, 232),
                selection_fg: Color32::WHITE,
                accordion_bg: Color32::from_rgb(232, 236, 242),
                accordion_open_bg: Color32::from_rgb(206, 232, 252),
                accordion_fg: Color32::from_rgb(15, 25, 45),
                button_bg: Color32::from_rgb(242, 244, 247),
                button_hover_bg: Color32::from_rgb(208, 235, 255),
                button_disabled_bg: Color32::from_rgb(232, 235, 238),
                button_border: Color32::from_rgb(142, 154, 168),
                text_primary: Color32::from_rgb(18, 22, 28),
                text_muted: Color32::from_rgb(92, 104, 118),
                text_disabled: Color32::from_rgb(148, 156, 166),
                year_blue: Color32::from_rgb(16, 62, 178),
                accent_blue: Color32::from_rgb(18, 86, 184),
                warn_bg: Color32::from_rgb(255, 245, 194),
                warn_border: Color32::from_rgb(204, 150, 12),
                warn_fg: Color32::from_rgb(112, 72, 0),
                ok_green: Color32::from_rgb(26, 148, 56),
                card_cream: Color32::from_rgb(255, 255, 226),
                badge_red: Color32::from_rgb(202, 32, 28),
            },
            AppTheme::WorkshopDark => Self {
                app_bg: Color32::from_rgb(22, 26, 32),
                panel_bg: Color32::from_rgb(28, 33, 41),
                frame_blue: Color32::from_rgb(33, 46, 64),
                frame_border: Color32::from_rgb(66, 86, 112),
                banner_bg: Color32::from_rgb(12, 28, 72),
                banner_fg: Color32::from_rgb(255, 228, 77),
                banner_sub: Color32::from_rgb(176, 206, 242),
                zebra_cyan: Color32::from_rgb(29, 41, 52),
                zebra_cream: Color32::from_rgb(36, 39, 44),
                selection_bg: Color32::from_rgb(38, 112, 208),
                selection_fg: Color32::WHITE,
                accordion_bg: Color32::from_rgb(38, 45, 56),
                accordion_open_bg: Color32::from_rgb(34, 62, 94),
                accordion_fg: Color32::from_rgb(232, 238, 246),
                button_bg: Color32::from_rgb(42, 49, 60),
                button_hover_bg: Color32::from_rgb(52, 74, 102),
                button_disabled_bg: Color32::from_rgb(31, 36, 44),
                button_border: Color32::from_rgb(76, 88, 104),
                text_primary: Color32::from_rgb(234, 239, 246),
                text_muted: Color32::from_rgb(154, 168, 184),
                text_disabled: Color32::from_rgb(98, 108, 122),
                year_blue: Color32::from_rgb(112, 178, 255),
                accent_blue: Color32::from_rgb(102, 172, 255),
                warn_bg: Color32::from_rgb(72, 56, 22),
                warn_border: Color32::from_rgb(212, 158, 42),
                warn_fg: Color32::from_rgb(255, 224, 130),
                ok_green: Color32::from_rgb(56, 192, 92),
                card_cream: Color32::from_rgb(42, 46, 52),
                badge_red: Color32::from_rgb(228, 72, 66),
            },
        }
    }
}

/// Baseline zoom factor so user scale 1.0 ("Normal") renders at 1.1x crisp workshop sizing.
pub const BASE_UI_SCALE: f32 = 1.1;

pub fn apply_theme(ctx: &egui::Context, theme: AppTheme, ui_scale: f32) {
    let pal = Palette::for_theme(theme);
    let mut visuals = match theme {
        AppTheme::ClassicWorkshop => Visuals::light(),
        AppTheme::WorkshopDark => Visuals::dark(),
    };
    visuals.window_fill = pal.panel_bg;
    visuals.panel_fill = pal.app_bg;
    visuals.extreme_bg_color = match theme {
        AppTheme::ClassicWorkshop => Color32::WHITE,
        AppTheme::WorkshopDark => Color32::from_rgb(18, 21, 27),
    };
    visuals.selection.bg_fill = pal.selection_bg;
    visuals.selection.stroke = Stroke::new(1.0, pal.selection_fg);
    visuals.widgets.inactive.bg_fill = pal.button_bg;
    visuals.widgets.inactive.weak_bg_fill = pal.button_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.button_border);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(3);
    visuals.widgets.hovered.bg_fill = pal.button_hover_bg;
    visuals.widgets.hovered.weak_bg_fill = pal.button_hover_bg;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, pal.selection_bg);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(3);
    visuals.widgets.active.bg_fill = pal.selection_bg;
    visuals.widgets.active.corner_radius = CornerRadius::same(3);
    visuals.override_text_color = Some(pal.text_primary);

    let mut style = Style::default();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(6.0, 5.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.scroll.bar_width = 12.0;

    let egui_theme = match theme {
        AppTheme::ClassicWorkshop => egui::Theme::Light,
        AppTheme::WorkshopDark => egui::Theme::Dark,
    };
    ctx.set_theme(egui_theme);
    ctx.set_style_of(egui_theme, style);
    ctx.set_zoom_factor((ui_scale * BASE_UI_SCALE).clamp(0.8, 2.2));
}
