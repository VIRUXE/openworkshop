use crate::theme::Palette;
use egui::{Color32, CornerRadius, FontId, RichText, Sense, Stroke, Ui, Vec2};
use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub enum UiAction {
    OpenImage {
        img_id: String,
        title: String,
        doc_hint: Option<String>,
    },
    OpenDtc(String),
    JumpToMid(String),
}

/// Renders a collapsible workshop section bar with a yellow directional arrow icon
/// (pointing right when collapsed, down when expanded).
pub fn workshop_accordion_bar(
    ui: &mut Ui,
    pal: &Palette,
    title: &str,
    count_hint: Option<usize>,
    is_open: bool,
    highlight_blue: bool,
) -> bool {
    let w = ui.available_width().max(180.0);
    let h = 28.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let bg = if is_open {
        pal.accordion_open_bg
    } else if resp.hovered() {
        pal.button_hover_bg
    } else {
        pal.accordion_bg
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(2), bg);
    p.line_segment(
        [
            egui::pos2(rect.left() + 1.0, rect.top() + 1.0),
            egui::pos2(rect.right() - 1.0, rect.top() + 1.0),
        ],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
    );
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0, pal.button_border),
        egui::StrokeKind::Inside,
    );

    // Yellow directional arrow badge on the left
    let ax = rect.left() + 16.0;
    let ay = rect.center().y;
    let arrow_pts = if is_open {
        // Downward arrow
        vec![
            egui::pos2(ax - 5.5, ay - 3.0),
            egui::pos2(ax + 5.5, ay - 3.0),
            egui::pos2(ax, ay + 5.0),
        ]
    } else {
        // Rightward arrow
        vec![
            egui::pos2(ax - 3.0, ay - 5.5),
            egui::pos2(ax + 5.0, ay),
            egui::pos2(ax - 3.0, ay + 5.5),
        ]
    };
    p.add(egui::Shape::convex_polygon(
        arrow_pts,
        Color32::from_rgb(255, 224, 20),
        Stroke::new(1.3, Color32::from_rgb(28, 34, 42)),
    ));

    let text_col = if highlight_blue {
        pal.accent_blue
    } else {
        pal.accordion_fg
    };
    p.text(
        egui::pos2(rect.left() + 30.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.5),
        text_col,
    );

    if let Some(cnt) = count_hint {
        p.text(
            egui::pos2(rect.right() - 10.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            tr_format!("{cnt} items", cnt = cnt),
            FontId::proportional(11.5),
            pal.text_muted,
        );
    }

    resp.clicked()
}

/// Renders a crisp yellow hazard warning triangle button (for inline technical notes).
pub fn warning_triangle_button(ui: &mut Ui, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(20.0, 18.0), Sense::click());
    let p = ui.painter();
    let pts = vec![
        egui::pos2(rect.center().x, rect.top() + 1.0),
        egui::pos2(rect.right() - 1.0, rect.bottom() - 1.5),
        egui::pos2(rect.left() + 1.0, rect.bottom() - 1.5),
    ];
    let fill = if resp.hovered() {
        Color32::from_rgb(255, 236, 70)
    } else {
        Color32::from_rgb(255, 212, 18)
    };
    p.add(egui::Shape::convex_polygon(
        pts,
        fill,
        Stroke::new(1.4, Color32::from_rgb(25, 25, 25)),
    ));
    p.text(
        egui::pos2(rect.center().x, rect.center().y + 2.0),
        egui::Align2::CENTER_CENTER,
        "!",
        FontId::proportional(11.5),
        Color32::BLACK,
    );
    resp.on_hover_text(tooltip).clicked()
}

/// Renders text with inline clickable `[GRef:<id>]` diagram chips AND optional clickable DTC code chips.
pub fn render_rich_text(
    ui: &mut Ui,
    pal: &Palette,
    text: &str,
    bold: bool,
    doc_hint: Option<&str>,
    link_dtcs: bool,
    actions: &mut Vec<UiAction>,
) {
    static TOKEN_RE: OnceLock<Regex> = OnceLock::new();
    let re = TOKEN_RE.get_or_init(|| {
        Regex::new(r"\[GRef:([^\]]+)\]|([PCBU][0-3][0-9A-F]{3}(?:-[0-9A-F]{2})?)").unwrap()
    });

    if !re.is_match(text) {
        let mut rt = RichText::new(text).color(pal.text_primary);
        if bold {
            rt = rt.strong();
        }
        ui.label(rt);
        return;
    }

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let mut last = 0;
        for cap in re.captures_iter(text) {
            let m = cap.get(0).unwrap();
            if m.start() > last {
                let seg = &text[last..m.start()];
                if !seg.is_empty() {
                    let mut rt = RichText::new(seg).color(pal.text_primary);
                    if bold {
                        rt = rt.strong();
                    }
                    ui.label(rt);
                }
            }
            if let Some(gref) = cap.get(1) {
                let img_id = gref.as_str().trim().to_string();
                let btn = egui::Button::new(
                    RichText::new(tr_format!("Diagram {img_id}", img_id = img_id))
                        .size(11.5)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(pal.accent_blue)
                .corner_radius(CornerRadius::same(3));
                if ui.add(btn).on_hover_text(tr!("Open zoomable diagram & callouts")).clicked() {
                    actions.push(UiAction::OpenImage {
                        title: tr_format!("Illustration {img_id}", img_id = img_id),
                        img_id,
                        doc_hint: doc_hint.map(str::to_string),
                    });
                }
            } else if let Some(dtc) = cap.get(2) {
                let code = dtc.as_str().to_string();
                if link_dtcs {
                    let btn = egui::Button::new(
                        RichText::new(&code)
                            .monospace()
                            .size(11.5)
                            .strong()
                            .color(pal.warn_fg),
                    )
                    .fill(pal.warn_bg)
                    .stroke(Stroke::new(1.0, pal.warn_border))
                    .corner_radius(CornerRadius::same(3));
                    if ui.add(btn).on_hover_text(tr!("Inspect DTC code details")).clicked() {
                        actions.push(UiAction::OpenDtc(code));
                    }
                } else {
                    let mut rt = RichText::new(code).color(pal.text_primary);
                    if bold {
                        rt = rt.strong();
                    }
                    ui.label(rt);
                }
            }
            last = m.end();
        }
        if last < text.len() {
            let seg = &text[last..];
            if !seg.is_empty() {
                let mut rt = RichText::new(seg).color(pal.text_primary);
                if bold {
                    rt = rt.strong();
                }
                ui.label(rt);
            }
        }
    });
}

pub fn badge_pill(ui: &mut Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(3))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).strong().color(fg));
        });
}
