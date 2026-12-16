use crate::data::models::MidLinks;
use crate::icons::{IconAtlas, IconId};
use crate::theme::Palette;
use egui::{Color32, CornerRadius, FontId, RichText, Sense, Stroke, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategoryKind {
    // Left column (10 slots)
    KnownFixes,
    TechnicalData,
    RepairTimes,
    WheelAlignment,
    TyrePressures,
    Timing,
    ServiceSchedules,
    ServiceIllustrations,
    EpbAndBattery,
    KeyProgramming,
    // Right column (10 slots)
    GuidedDiagnostics,
    DiagnosticTroubleCodes,
    EmComponentTesting,
    EmPinData,
    EmTroubleShooter,
    Airbags,
    AirConditioning,
    Abs,
    ComponentLocations,
    WiringDiagrams,
}

impl CategoryKind {
    pub const LEFT_COLUMN: &'static [CategoryKind] = &[
        Self::KnownFixes,
        Self::TechnicalData,
        Self::RepairTimes,
        Self::WheelAlignment,
        Self::TyrePressures,
        Self::Timing,
        Self::ServiceSchedules,
        Self::ServiceIllustrations,
        Self::EpbAndBattery,
        Self::KeyProgramming,
    ];

    pub const RIGHT_COLUMN: &'static [CategoryKind] = &[
        Self::GuidedDiagnostics,
        Self::DiagnosticTroubleCodes,
        Self::EmComponentTesting,
        Self::EmPinData,
        Self::EmTroubleShooter,
        Self::Airbags,
        Self::AirConditioning,
        Self::Abs,
        Self::ComponentLocations,
        Self::WiringDiagrams,
    ];

    /// Top toolbar order for the quick-access icon strip.
    pub const TOOLBAR_ORDER: &'static [CategoryKind] = &[
        Self::KnownFixes,
        Self::GuidedDiagnostics,
        Self::TechnicalData,
        Self::RepairTimes,
        Self::WheelAlignment,
        Self::TyrePressures,
        Self::Timing,
        Self::ServiceSchedules,
        Self::ServiceIllustrations,
        Self::EpbAndBattery,
        Self::KeyProgramming,
        Self::DiagnosticTroubleCodes,
        Self::EmComponentTesting,
        Self::EmPinData,
        Self::EmTroubleShooter,
        Self::Airbags,
        Self::AirConditioning,
        Self::Abs,
        Self::ComponentLocations,
        Self::WiringDiagrams,
    ];

    pub fn icon(self, timing_drive: Option<&str>) -> IconId {
        match self {
            Self::KnownFixes => IconId::Fixes,
            Self::TechnicalData => IconId::TechData,
            Self::RepairTimes => IconId::RepairTimes,
            Self::WheelAlignment => IconId::Wam,
            Self::TyrePressures => IconId::Tyres,
            Self::Timing => match timing_drive {
                Some("timing-chain") => IconId::TChain,
                Some("timing-gears") => IconId::TGears,
                _ => IconId::TimingBelts,
            },
            Self::ServiceSchedules => IconId::ServiceSchInd,
            Self::ServiceIllustrations => IconId::ServiceIll,
            Self::EpbAndBattery => IconId::EpbBd,
            Self::KeyProgramming => IconId::KeyPro,
            Self::GuidedDiagnostics => IconId::Gd,
            Self::DiagnosticTroubleCodes => IconId::Fault,
            Self::EmComponentTesting => IconId::EmanCom,
            Self::EmPinData => IconId::EmanPin,
            Self::EmTroubleShooter => IconId::EmanTrou,
            Self::Airbags => IconId::Airbags,
            Self::AirConditioning => IconId::Ac,
            Self::Abs => IconId::Abs,
            Self::ComponentLocations => IconId::Comp,
            Self::WiringDiagrams => IconId::Wd,
        }
    }

    pub fn label_lines(self, timing_drive: Option<&str>) -> (&'static str, Option<&'static str>) {
        match self {
            Self::KnownFixes => (tr!("Known fixes and bulletins"), None),
            Self::TechnicalData => (tr!("Technical data"), None),
            Self::RepairTimes => (tr!("Repair times"), None),
            Self::WheelAlignment => (tr!("Wheel alignment"), None),
            Self::TyrePressures => (tr!("Tyre pressures"), Some(tr!("Tyre pressure monitoring system"))),
            Self::Timing => match timing_drive {
                Some("timing-chain") => (tr!("Timing chains"), None),
                Some("timing-gears") => (tr!("Timing gears"), None),
                _ => (tr!("Timing belts"), None),
            },
            Self::ServiceSchedules => (tr!("Service schedules"), Some(tr!("Service indicator"))),
            Self::ServiceIllustrations => (tr!("Service illustrations"), None),
            Self::EpbAndBattery => (
                tr!("Electric parking brake"),
                Some(tr!("Battery disconnection and reconnection")),
            ),
            Self::KeyProgramming => (tr!("Key programming"), None),
            Self::GuidedDiagnostics => (tr!("Guided Diagnostics"), None),
            Self::DiagnosticTroubleCodes => (tr!("Diagnostic trouble codes"), None),
            Self::EmComponentTesting => (tr!("Engine management"), Some(tr!("Component testing"))),
            Self::EmPinData => (tr!("Engine management"), Some(tr!("Pin data"))),
            Self::EmTroubleShooter => (tr!("Engine management"), Some(tr!("Trouble shooter"))),
            Self::Airbags => ("Airbags", None),
            Self::AirConditioning => (tr!("Air conditioning"), None),
            Self::Abs => (tr!("Anti-lock brake systems"), None),
            Self::ComponentLocations => (tr!("Component locations"), None),
            Self::WiringDiagrams => (tr!("Wiring diagrams"), None),
        }
    }

    pub fn short_title(self, timing_drive: Option<&str>) -> &'static str {
        let (a, b) = self.label_lines(timing_drive);
        match (self, b) {
            (Self::EmComponentTesting, _) => tr!("Engine management - Component testing"),
            (Self::EmPinData, _) => tr!("Engine management - Pin data"),
            (Self::EmTroubleShooter, _) => tr!("Engine management - Trouble shooter"),
            _ => a,
        }
    }

    pub fn from_cli_name(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "tsb" | "fixes" => Some(Self::KnownFixes),
            "td" | "techdata" => Some(Self::TechnicalData),
            "rt" | "repairtimes" => Some(Self::RepairTimes),
            "wa" | "wam" => Some(Self::WheelAlignment),
            "tp" | "tyres" | "tpms" => Some(Self::TyrePressures),
            "tb" | "timing" => Some(Self::Timing),
            "sg" | "sgint" | "service" => Some(Self::ServiceSchedules),
            "serviceill" | "ill" => Some(Self::ServiceIllustrations),
            "epb" | "bd" => Some(Self::EpbAndBattery),
            "kp" | "keypro" => Some(Self::KeyProgramming),
            "gd" | "guideddiag" => Some(Self::GuidedDiagnostics),
            "dtc" | "dtcdocs" => Some(Self::DiagnosticTroubleCodes),
            "em" | "emancom" => Some(Self::EmComponentTesting),
            "po" | "emanpin" => Some(Self::EmPinData),
            "emts" | "emantrou" => Some(Self::EmTroubleShooter),
            "srs" | "airbags" => Some(Self::Airbags),
            "ac" => Some(Self::AirConditioning),
            "abs" => Some(Self::Abs),
            "ecl" | "comp" => Some(Self::ComponentLocations),
            "wd" | "wiring" => Some(Self::WiringDiagrams),
            _ => None,
        }
    }

    pub fn count_for(self, links: &MidLinks) -> usize {
        let gfx = |k: &str| links.type2_gfx.get(k).map_or(0, Vec::len);
        match self {
            Self::KnownFixes => links.count("tsb"),
            Self::TechnicalData => links.count("td"),
            Self::RepairTimes => links.sum(&["rt", "rtincjob"]),
            Self::WheelAlignment => links.count("wa"),
            Self::TyrePressures => links.sum(&["tp", "tpms"]),
            Self::Timing => links.count("tb"),
            Self::ServiceSchedules => links.sum(&["sgint", "si", "sgsum"]),
            Self::ServiceIllustrations => links.service_ills.len(),
            Self::EpbAndBattery => links.sum(&["epb", "bd"]) + gfx("bd"),
            Self::KeyProgramming => links.count("kp"),
            Self::GuidedDiagnostics => links.count("guideddiag"),
            Self::DiagnosticTroubleCodes => links.count("dtcdocs") + gfx("dtcdocs"),
            Self::EmComponentTesting => links.sum(&["em", "emgen"]) + gfx("em"),
            Self::EmPinData => links.count("po"),
            Self::EmTroubleShooter => links.sum(&["emts", "sl"]),
            Self::Airbags => links.sum(&["srs", "sd"]) + gfx("srs"),
            Self::AirConditioning => links.count("ac") + gfx("ac"),
            Self::Abs => links.count("abs") + gfx("abs"),
            Self::ComponentLocations => links.count("ecl") + gfx("ecl"),
            Self::WiringDiagrams => links.count("wd") + gfx("wd"),
        }
    }
}

/// Renders the tr!("Choose data category") 2x10 steel-blue framed icon+button grid.
pub fn show_category_grid(
    ui: &mut Ui,
    pal: &Palette,
    icons: &IconAtlas,
    links: &MidLinks,
    timing_drive: Option<&str>,
) -> Option<CategoryKind> {
    let mut clicked = None;

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(pal.frame_blue)
            .stroke(Stroke::new(1.5, pal.frame_border))
            .inner_margin(egui::Margin::symmetric(14, 12))
            .corner_radius(CornerRadius::same(3))
            .show(ui, |ui| {
                let avail_w = ui.available_width();
                let col_gap = 18.0;
                let col_w = ((avail_w - col_gap) / 2.0).max(260.0);

                ui.horizontal_top(|ui| {
                    // Left 10 categories
                    ui.vertical(|ui| {
                        ui.set_width(col_w);
                        for (idx, &cat) in CategoryKind::LEFT_COLUMN.iter().enumerate() {
                            if idx == 1 {
                                ui.add_space(6.0);
                            }
                            let cnt = cat.count_for(links);
                            if category_row_button(ui, pal, icons, cat, timing_drive, cnt, col_w) {
                                clicked = Some(cat);
                            }
                            ui.add_space(5.0);
                        }
                    });

                    ui.add_space(col_gap);

                    // Right 10 categories
                    ui.vertical(|ui| {
                        ui.set_width(col_w);
                        for (idx, &cat) in CategoryKind::RIGHT_COLUMN.iter().enumerate() {
                            if idx == 1 {
                                ui.add_space(6.0);
                            }
                            let cnt = cat.count_for(links);
                            if category_row_button(ui, pal, icons, cat, timing_drive, cnt, col_w) {
                                clicked = Some(cat);
                            }
                            ui.add_space(5.0);
                        }
                    });
                });
            });
    });

    clicked
}

fn category_row_button(
    ui: &mut Ui,
    pal: &Palette,
    icons: &IconAtlas,
    cat: CategoryKind,
    timing_drive: Option<&str>,
    count: usize,
    total_w: f32,
) -> bool {
    let enabled = count > 0;
    let row_h = 42.0;
    let icon_size = 42.0;
    let gap = 8.0;
    let btn_w = (total_w - icon_size - gap).max(120.0);
    let mut activated = false;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;

        // Square beveled icon tile (colored when available, blank recessed square when disabled)
        let (icon_rect, icon_resp) = ui.allocate_exact_size(
            Vec2::splat(icon_size),
            if enabled { Sense::click() } else { Sense::hover() },
        );
        let painter = ui.painter();
        if enabled {
            if let Some(tex) = icons.get(cat.icon(timing_drive), true) {
                painter.image(
                    tex.id(),
                    icon_rect.shrink(1.5),
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            // Crisp 3D bevel frame around icon
            painter.rect_stroke(
                icon_rect,
                CornerRadius::same(2),
                Stroke::new(
                    1.5,
                    if icon_resp.hovered() {
                        pal.selection_bg
                    } else {
                        pal.button_border
                    },
                ),
                egui::StrokeKind::Inside,
            );
        } else {
            // Empty recessed tile when module has no data for this vehicle
            painter.rect_filled(icon_rect, CornerRadius::same(2), pal.frame_blue);
            painter.rect_stroke(
                icon_rect,
                CornerRadius::same(2),
                Stroke::new(1.2, pal.frame_border),
                egui::StrokeKind::Inside,
            );
        }

        // Wide category button
        let (btn_rect, btn_resp) = ui.allocate_exact_size(
            Vec2::new(btn_w, row_h),
            if enabled { Sense::click() } else { Sense::hover() },
        );
        let painter = ui.painter();
        let hovered = enabled && (btn_resp.hovered() || icon_resp.hovered());
        let bg = if !enabled {
            pal.button_disabled_bg
        } else if hovered {
            pal.button_hover_bg
        } else {
            pal.button_bg
        };
        let border_col = if hovered {
            pal.selection_bg
        } else {
            pal.button_border
        };

        painter.rect_filled(btn_rect, CornerRadius::same(3), bg);
        // Subtle top highlight line for raised bevel feel
        if enabled {
            painter.line_segment(
                [
                    egui::pos2(btn_rect.left() + 2.0, btn_rect.top() + 1.5),
                    egui::pos2(btn_rect.right() - 2.0, btn_rect.top() + 1.5),
                ],
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 110)),
            );
        }
        painter.rect_stroke(
            btn_rect,
            CornerRadius::same(3),
            Stroke::new(if hovered { 1.6 } else { 1.1 }, border_col),
            egui::StrokeKind::Inside,
        );

        let (line1, line2) = cat.label_lines(timing_drive);
        let text_col = if enabled {
            pal.text_primary
        } else {
            pal.text_disabled
        };
        let bold_first = matches!(cat, CategoryKind::KnownFixes) && enabled;

        if let Some(l2) = line2 {
            painter.text(
                egui::pos2(btn_rect.center().x, btn_rect.top() + 12.5),
                egui::Align2::CENTER_CENTER,
                line1,
                FontId::proportional(13.5),
                text_col,
            );
            painter.text(
                egui::pos2(btn_rect.center().x, btn_rect.bottom() - 12.0),
                egui::Align2::CENTER_CENTER,
                l2,
                FontId::proportional(12.5),
                text_col,
            );
        } else {
            let font = if bold_first {
                FontId::proportional(14.5)
            } else {
                FontId::proportional(14.0)
            };
            painter.text(
                btn_rect.center(),
                egui::Align2::CENTER_CENTER,
                line1,
                font,
                text_col,
            );
        }

        // Subtle record count pill on right edge when enabled
        if enabled {
            let pill_txt = format!("{count}");
            let pill_pos = egui::pos2(btn_rect.right() - 14.0, btn_rect.center().y);
            painter.text(
                pill_pos,
                egui::Align2::RIGHT_CENTER,
                pill_txt,
                FontId::proportional(11.0),
                pal.text_muted,
            );
        }

        if enabled && (btn_resp.clicked() || icon_resp.clicked()) {
            activated = true;
        }
        let tip = if enabled {
            tr_format!("Open {} ({count} linked items)", cat.short_title(timing_drive), count = count)
        } else {
            tr_format!("No {} data for this vehicle", cat.short_title(timing_drive))
        };
        btn_resp.on_hover_text(RichText::new(tip));
    });

    activated
}
