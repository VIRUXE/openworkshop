use crate::data::models::{DirectGraphicLink, DocView};
use crate::theme::Palette;
use crate::ui::common::{badge_pill, render_rich_text, UiAction};
use egui::{Color32, CornerRadius, RichText, ScrollArea, Stroke, Ui};
use serde_json::Value;

#[derive(Default)]
pub struct DocReaderState {
    pub selected_idx: usize,
    pub list_filter: String,
    pub body_filter: String,
    pub active_badge_filter: Option<String>,
}

/// Unified workshop document viewer with searchable left list (when >1 document or direct graphics exist)
/// and structured right reading pane preserving headings, steps, tables, parts lists, notes,
/// clickable `[GRef:<id>]` diagram chips, and clickable inline DTC codes.
pub fn show_doc_list_reader(
    ui: &mut Ui,
    pal: &Palette,
    docs: &[DocView],
    direct_graphics: &[DirectGraphicLink],
    section_title: &str,
    state: &mut DocReaderState,
    actions: &mut Vec<UiAction>,
) {
    if docs.is_empty() && direct_graphics.is_empty() {
        ui.label(
            RichText::new(tr_format!("No {section_title} records linked to this vehicle.", section_title = section_title))
                .color(pal.text_muted),
        );
        return;
    }

    // Collect distinct filter badges (e.g. TSB fixtypes like tr!("ABS/Brakes"), tr!("Fuel system"))
    let mut all_badges: Vec<String> = Vec::new();
    for d in docs {
        for b in &d.badges {
            if !all_badges.contains(b) {
                all_badges.push(b.clone());
            }
        }
    }
    all_badges.sort();

    // Direct MIDLINKS Type=2 diagrams strip (e.g. WD* wiring diagrams, ECLF fuses, ACCD AC circuits, DTCDLC OBD socket!)
    if !direct_graphics.is_empty() {
        egui::Frame::new()
            .fill(pal.accordion_open_bg)
            .stroke(Stroke::new(1.0, pal.frame_border))
            .corner_radius(CornerRadius::same(3))
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(tr_format!("Direct Diagrams ({}):", direct_graphics.len()))
                            .strong()
                            .size(12.5)
                            .color(pal.accent_blue),
                    );
                    for g in direct_graphics {
                        let btn = egui::Button::new(
                            RichText::new(format!("{} [{}]", g.title, g.img_id))
                                .size(12.0)
                                .color(Color32::WHITE),
                        )
                        .fill(pal.accent_blue)
                        .corner_radius(CornerRadius::same(3));
                        if ui.add(btn).clicked() {
                            actions.push(UiAction::OpenImage {
                                img_id: g.img_id.clone(),
                                title: format!("{} ({})", g.title, g.category_code),
                                doc_hint: None,
                            });
                        }
                    }
                });
            });
        ui.add_space(5.0);
    }

    if docs.is_empty() {
        return;
    }

    let q_list = state.list_filter.trim().to_lowercase();
    let filtered_indices: Vec<usize> = docs
        .iter()
        .enumerate()
        .filter(|(_, d)| {
            if let Some(ref bf) = state.active_badge_filter {
                if !d.badges.iter().any(|b| b == bf) {
                    return false;
                }
            }
            if q_list.is_empty() {
                return true;
            }
            d.title.to_lowercase().contains(&q_list)
                || d.key.to_lowercase().contains(&q_list)
                || d.subtitle.to_lowercase().contains(&q_list)
                || d.family.to_lowercase().contains(&q_list)
                || d.badges.iter().any(|b| b.to_lowercase().contains(&q_list))
        })
        .map(|(i, _)| i)
        .collect();

    if !filtered_indices.contains(&state.selected_idx) {
        if let Some(&first) = filtered_indices.first() {
            state.selected_idx = first;
        }
    }

    let show_sidebar = docs.len() > 1;
    let avail_w = ui.available_width().max(500.0);
    let side_w = if show_sidebar {
        (avail_w * 0.30).clamp(220.0, 340.0)
    } else {
        0.0
    };
    let avail_h = ui.available_height().max(260.0);

    ui.horizontal_top(|ui| {
        if show_sidebar {
            egui::Frame::new()
                .fill(pal.panel_bg)
                .stroke(Stroke::new(1.0, pal.button_border))
                .corner_radius(CornerRadius::same(3))
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_min_width(side_w - 14.0);
                        ui.set_max_width(side_w - 14.0);
                        ui.set_min_height(avail_h - 10.0);
                        ui.set_max_height(avail_h - 10.0);

                    ui.label(
                        RichText::new(format!("{section_title} ({}/{})", filtered_indices.len(), docs.len()))
                            .strong()
                            .size(13.0)
                            .color(pal.accent_blue),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut state.list_filter)
                            .desired_width(f32::INFINITY)
                            .hint_text(tr!("Filter list...")),
                    );
                    if !all_badges.is_empty() && all_badges.len() <= 20 {
                        ui.add_space(3.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .selectable_label(state.active_badge_filter.is_none(), tr!("All"))
                                .clicked()
                            {
                                state.active_badge_filter = None;
                            }
                            for b in &all_badges {
                                let sel = state.active_badge_filter.as_deref() == Some(b.as_str());
                                if ui.selectable_label(sel, RichText::new(b).size(11.0)).clicked() {
                                    state.active_badge_filter = if sel { None } else { Some(b.clone()) };
                                }
                            }
                        });
                    }
                    ui.separator();

                    ScrollArea::vertical()
                        .id_salt(("doc_list", section_title))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for &idx in &filtered_indices {
                                let doc = &docs[idx];
                                let sel = state.selected_idx == idx;
                                let bg = if sel {
                                    pal.selection_bg
                                } else {
                                    pal.button_bg
                                };
                                let fg = if sel {
                                    pal.selection_fg
                                } else {
                                    pal.text_primary
                                };
                                let resp = egui::Frame::new()
                                    .fill(bg)
                                    .stroke(Stroke::new(0.8, pal.button_border))
                                    .corner_radius(CornerRadius::same(2))
                                    .inner_margin(egui::Margin::symmetric(6, 5))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(&doc.title).strong().size(12.5).color(fg),
                                        );
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                RichText::new(format!("{} · {}", doc.family, doc.key))
                                                    .size(11.0)
                                                    .color(if sel { pal.selection_fg } else { pal.text_muted }),
                                            );
                                            if !doc.grefs.is_empty() {
                                                ui.label(
                                                    RichText::new(format!("· {} fig", doc.grefs.len()))
                                                        .size(11.0)
                                                        .color(if sel { pal.selection_fg } else { pal.accent_blue }),
                                                );
                                            }
                                        });
                                    })
                                    .response
                                    .interact(egui::Sense::click());
                                if resp.clicked() {
                                    state.selected_idx = idx;
                                }
                                ui.add_space(3.0);
                            }
                        });
                    });
                });
            ui.add_space(6.0);
        }

        // Right reading pane
        let body_w = (ui.available_width() - 4.0).max(280.0);
        egui::Frame::new()
            .fill(pal.panel_bg)
            .stroke(Stroke::new(1.0, pal.button_border))
            .corner_radius(CornerRadius::same(3))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(body_w - 20.0);
                    ui.set_max_width(body_w - 20.0);
                    ui.set_min_height(avail_h - 10.0);
                    ui.set_max_height(avail_h - 10.0);

                if let Some(doc) = docs.get(state.selected_idx) {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&doc.title)
                                .strong()
                                .size(15.5)
                                .color(pal.accent_blue),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut state.body_filter)
                                    .desired_width(180.0)
                                    .hint_text(tr!("Find in document...")),
                            );
                        });
                    });

                    ui.horizontal_wrapped(|ui| {
                        badge_pill(ui, &doc.family, pal.banner_bg, pal.banner_fg);
                        badge_pill(ui, &doc.key, pal.accordion_open_bg, pal.text_primary);
                        for b in &doc.badges {
                            badge_pill(ui, b, pal.warn_bg, pal.warn_fg);
                        }
                        if !doc.subtitle.is_empty() && doc.subtitle != doc.title {
                            ui.label(
                                RichText::new(&doc.subtitle)
                                    .size(12.0)
                                    .color(pal.text_muted),
                            );
                        }
                    });
                    ui.separator();

                    ScrollArea::vertical()
                        .id_salt(("doc_body", &doc.key))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            render_doc_body(ui, pal, doc, &state.body_filter, actions);
                        });
                } else {
                    ui.label(RichText::new(tr!("Select a document from the list.")).color(pal.text_muted));
                }
                });
            });
    });
}

pub fn render_doc_body(
    ui: &mut Ui,
    pal: &Palette,
    doc: &DocView,
    body_filter: &str,
    actions: &mut Vec<UiAction>,
) {
    let q = body_filter.trim().to_lowercase();
    let link_dtcs = true;

    // Quick figure chips bar if document lists grefs
    if !doc.grefs.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(tr!("Figures:"))
                    .strong()
                    .size(12.0)
                    .color(pal.text_muted),
            );
            for gid in &doc.grefs {
                if gid.starts_with("fig") {
                    continue;
                }
                let btn = egui::Button::new(
                    RichText::new(format!("Fig {gid}"))
                        .size(11.5)
                        .color(Color32::WHITE),
                )
                .fill(pal.accent_blue)
                .corner_radius(CornerRadius::same(3));
                if ui.add(btn).clicked() {
                    actions.push(UiAction::OpenImage {
                        img_id: gid.clone(),
                        title: tr_format!("{} - Figure {gid}", doc.key, gid = gid),
                        doc_hint: Some(doc.key.clone()),
                    });
                }
            }
        });
        ui.add_space(6.0);
    }

    // Special TSB structured sections (Problem / Cause / Remedy / Parts) if present
    let is_tsb = doc.raw.get("kind").and_then(Value::as_str) == Some("tsb-doc");
    if is_tsb {
        render_tsb_parts_summary(ui, pal, &doc.raw);
    }

    // Render ordered `blocks` array shared across TSB, EM, EMTS, EMGEN, TB, DiagDocs, HtmlDocs, DTCDocs!
    if let Some(blocks) = doc.raw.get("blocks").and_then(Value::as_array) {
        let mut table_row_idx = 0usize;
        for blk in blocks {
            let btype = blk.get("type").and_then(Value::as_str).unwrap_or("");
            let tag = blk.get("tag").and_then(Value::as_str).unwrap_or("");
            let text = blk.get("text").and_then(Value::as_str).unwrap_or("").trim();

            if !q.is_empty() {
                let mut matches = text.to_lowercase().contains(&q);
                if !matches {
                    if let Some(cells) = blk.get("cells").and_then(Value::as_array) {
                        matches = cells
                            .iter()
                            .filter_map(Value::as_str)
                            .any(|c| c.to_lowercase().contains(&q));
                    }
                }
                if !matches {
                    continue;
                }
            }

            if btype == "heading" || tag.starts_with("txhd") || tag == "h1" || tag == "h2" || tag == "h3" {
                table_row_idx = 0;
                if text.is_empty() || text.eq_ignore_ascii_case("Main Text") {
                    continue;
                }
                let lvl = blk.get("level").and_then(Value::as_u64).unwrap_or(2);
                ui.add_space(if lvl <= 2 { 8.0 } else { 4.0 });
                let sz = match lvl {
                    1 => 15.5,
                    2 => 14.5,
                    3 => 13.5,
                    _ => 13.0,
                };
                egui::Frame::new()
                    .fill(if lvl <= 2 {
                        pal.accordion_open_bg
                    } else {
                        Color32::TRANSPARENT
                    })
                    .inner_margin(egui::Margin::symmetric(if lvl <= 2 { 6 } else { 0 }, 3))
                    .corner_radius(CornerRadius::same(2))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if text.contains("[GRef:") {
                                render_rich_text(ui, pal, text, true, Some(&doc.key), false, actions);
                            } else {
                                ui.label(
                                    RichText::new(text)
                                        .strong()
                                        .size(sz)
                                        .color(pal.accent_blue),
                                );
                            }
                        });
                    });
            } else if let Some(cells) = blk.get("cells").and_then(Value::as_array) {
                let is_hdr = btype.contains("header") || tag.contains("th");
                let bg = if is_hdr {
                    pal.accordion_bg
                } else if table_row_idx % 2 == 0 {
                    pal.zebra_cyan
                } else {
                    pal.zebra_cream
                };
                table_row_idx += 1;
                let cols = cells.len().max(1);
                let col_w = ((ui.available_width() - 16.0) / cols as f32).max(95.0);
                egui::Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(0.5, pal.button_border.linear_multiply(0.5)))
                    .inner_margin(egui::Margin::symmetric(6, 3))
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            for cell in cells {
                                let ctxt = cell.as_str().unwrap_or("").trim();
                                ui.allocate_ui_with_layout(
                                    egui::vec2(col_w, 18.0),
                                    egui::Layout::left_to_right(egui::Align::TOP),
                                    |ui| {
                                        ui.set_max_width(col_w);
                                        render_rich_text(
                                            ui,
                                            pal,
                                            ctxt,
                                            is_hdr,
                                            Some(&doc.key),
                                            link_dtcs,
                                            actions,
                                        );
                                    },
                                );
                            }
                        });
                    });
            } else if btype == "note" || btype == "warning" || tag.contains("note") || tag.contains("warn") {
                if text.is_empty() {
                    continue;
                }
                ui.add_space(3.0);
                egui::Frame::new()
                    .fill(pal.warn_bg)
                    .stroke(Stroke::new(1.0, pal.warn_border))
                    .corner_radius(CornerRadius::same(3))
                    .inner_margin(egui::Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        render_rich_text(ui, pal, text, false, Some(&doc.key), link_dtcs, actions);
                    });
                ui.add_space(3.0);
            } else if btype == "list-item" || tag == "li" || tag == "txbos" || tag == "txbsc" {
                if text.is_empty() {
                    continue;
                }
                ui.horizontal_top(|ui| {
                    ui.label(RichText::new("•").strong().color(pal.accent_blue));
                    render_rich_text(ui, pal, text, false, Some(&doc.key), link_dtcs, actions);
                });
            } else if !text.is_empty() {
                render_rich_text(ui, pal, text, false, Some(&doc.key), link_dtcs, actions);
                ui.add_space(2.0);
            }
        }
    }
}

fn render_tsb_parts_summary(ui: &mut Ui, pal: &Palette, raw: &Value) {
    if let Some(parts) = raw.get("parts").and_then(Value::as_array) {
        if !parts.is_empty() {
            egui::Frame::new()
                .fill(pal.card_cream)
                .stroke(Stroke::new(1.0, pal.warn_border))
                .corner_radius(CornerRadius::same(3))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(tr!("Replacement Parts Referenced"))
                            .strong()
                            .size(13.0)
                            .color(pal.warn_fg),
                    );
                    for p in parts {
                        let desc = p.get("description").and_then(Value::as_str).unwrap_or("");
                        let pno = p.get("part_number").and_then(Value::as_str).unwrap_or("");
                        let qty = p.get("quantity").and_then(Value::as_str).unwrap_or("");
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(format!("• {desc}")).strong());
                            if !pno.is_empty() {
                                badge_pill(ui, &format!("P/N {pno}"), pal.accordion_open_bg, pal.accent_blue);
                            }
                            if !qty.is_empty() {
                                ui.label(RichText::new(tr_format!("Qty: {qty}", qty = qty)).color(pal.text_muted));
                            }
                        });
                    }
                });
            ui.add_space(6.0);
        }
    }
}
