use crate::data::models::DocView;
use crate::theme::Palette;
use crate::ui::common::{badge_pill, render_rich_text, UiAction};
use crate::ui::doc_reader::render_doc_body;
use egui::{Color32, CornerRadius, RichText, ScrollArea, Stroke, Ui};
use serde_json::Value;
use std::collections::HashSet;

#[derive(Default)]
pub struct TimingState {
    pub expanded_raw_tb: HashSet<String>,
}

pub fn show_timing_module(
    ui: &mut Ui,
    pal: &Palette,
    procedures: &[Value],
    tb_docs: &[DocView],
    state: &mut TimingState,
    actions: &mut Vec<UiAction>,
) {
    if procedures.is_empty() && tb_docs.is_empty() {
        ui.label(
            RichText::new(tr!("No timing belt / chain / gear procedures linked to this vehicle."))
                .color(pal.text_muted),
        );
        return;
    }

    ScrollArea::vertical()
        .id_salt("timing_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for proc in procedures {
                let id = proc.get("id").and_then(Value::as_str).unwrap_or("");
                let title = proc
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or(tr!("Timing Procedure"));
                let drive = proc
                    .get("type")
                    .and_then(Value::as_str)
                    .or_else(|| {
                        proc.get("metadata")
                            .and_then(|m| m.get("driveType"))
                            .and_then(Value::as_str)
                    })
                    .unwrap_or("timing-belt");

                egui::Frame::new()
                    .fill(pal.panel_bg)
                    .stroke(Stroke::new(1.2, pal.frame_border))
                    .corner_radius(CornerRadius::same(3))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(title)
                                    .strong()
                                    .size(16.0)
                                    .color(pal.accent_blue),
                            );
                            badge_pill(
                                ui,
                                &drive.to_uppercase(),
                                pal.banner_bg,
                                pal.banner_fg,
                            );
                            if !id.is_empty() {
                                ui.label(
                                    RichText::new(id).size(11.5).color(pal.text_muted),
                                );
                            }
                        });
                        ui.add_space(6.0);

                        // Linked timing replacement interval banner
                        if let Some(iv) = proc.get("timing_interval") {
                            render_timing_interval_box(ui, pal, iv);
                            ui.add_space(6.0);
                        }

                        // Safety / engine damage warnings
                        if let Some(warns) = proc.get("warnings").and_then(Value::as_array) {
                            if !warns.is_empty() {
                                egui::Frame::new()
                                    .fill(pal.warn_bg)
                                    .stroke(Stroke::new(1.2, pal.warn_border))
                                    .corner_radius(CornerRadius::same(3))
                                    .inner_margin(egui::Margin::same(8))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(tr!("⚠ Warnings & Precautions"))
                                                .strong()
                                                .color(pal.warn_fg),
                                        );
                                        for w in warns.iter().filter_map(Value::as_str) {
                                            ui.label(
                                                RichText::new(format!("• {w}"))
                                                    .size(12.5)
                                                    .color(pal.warn_fg),
                                            );
                                        }
                                    });
                                ui.add_space(6.0);
                            }
                        }

                        // Special tools & locking pins
                        if let Some(tools) = proc.get("specialTools").and_then(Value::as_array) {
                            if !tools.is_empty() {
                                ui.label(
                                    RichText::new(tr!("Special Tools"))
                                        .strong()
                                        .size(13.5)
                                        .color(pal.accent_blue),
                                );
                                for t in tools {
                                    let txt = t
                                        .as_str()
                                        .or_else(|| t.get("name").and_then(Value::as_str))
                                        .unwrap_or("");
                                    if !txt.is_empty() {
                                        ui.label(format!("  • {txt}"));
                                    }
                                }
                                ui.add_space(5.0);
                            }
                        }

                        // Prerequisites
                        if let Some(prereqs) = proc.get("prerequisites").and_then(Value::as_array) {
                            if !prereqs.is_empty() {
                                ui.label(
                                    RichText::new(tr!("Prerequisites"))
                                        .strong()
                                        .size(13.5)
                                        .color(pal.accent_blue),
                                );
                                for p in prereqs.iter().filter_map(Value::as_str) {
                                    ui.label(format!("  • {p}"));
                                }
                                ui.add_space(5.0);
                            }
                        }

                        // Step-by-step valve timing procedure
                        if let Some(steps) = proc.get("steps").and_then(Value::as_array) {
                            ui.label(
                                RichText::new(tr_format!("Procedure Steps ({})", steps.len()))
                                    .strong()
                                    .size(14.0)
                                    .color(pal.accent_blue),
                            );
                            ui.add_space(3.0);
                            for (i, st) in steps.iter().enumerate() {
                                let bg = if i % 2 == 0 {
                                    pal.zebra_cyan
                                } else {
                                    pal.zebra_cream
                                };
                                let txt = st
                                    .get("instruction")
                                    .or_else(|| st.get("text"))
                                    .and_then(Value::as_str)
                                    .or_else(|| st.as_str())
                                    .unwrap_or("");
                                let is_mark = st
                                    .get("alignmentMark")
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false)
                                    || st
                                        .get("kind")
                                        .and_then(Value::as_str)
                                        .is_some_and(|k| k.contains("mark"));
                                egui::Frame::new()
                                    .fill(bg)
                                    .inner_margin(egui::Margin::symmetric(8, 4))
                                    .show(ui, |ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                RichText::new(format!("{}.", i + 1))
                                                    .strong()
                                                    .color(pal.accent_blue),
                                            );
                                            if is_mark {
                                                badge_pill(
                                                    ui,
                                                    tr!("TIMING MARK"),
                                                    pal.badge_red,
                                                    Color32::WHITE,
                                                );
                                            }
                                            render_rich_text(
                                                ui,
                                                pal,
                                                txt,
                                                false,
                                                Some(id),
                                                false,
                                                actions,
                                            );
                                        });
                                    });
                            }
                        }

                        // Optional full raw TB.IDF document expander
                        if let Some(tb_key) = proc
                            .get("document")
                            .and_then(|d| d.get("uri"))
                            .and_then(Value::as_str)
                            .and_then(|u| u.split_once('#').map(|(_, f)| f))
                        {
                            if let Some(doc) = tb_docs.iter().find(|d| d.key == tb_key) {
                                ui.add_space(6.0);
                                let mut open = state.expanded_raw_tb.contains(tb_key);
                                if ui
                                    .button(if open {
                                        tr_format!("▼ Hide full TB source document ({tb_key})", tb_key = tb_key)
                                    } else {
                                        tr_format!("▶ Show full TB source document ({tb_key})", tb_key = tb_key)
                                    })
                                    .clicked()
                                {
                                    open = !open;
                                    if open {
                                        state.expanded_raw_tb.insert(tb_key.to_string());
                                    } else {
                                        state.expanded_raw_tb.remove(tb_key);
                                    }
                                }
                                if open {
                                    ui.add_space(4.0);
                                    render_doc_body(ui, pal, doc, "", actions);
                                }
                            }
                        }
                    });
                ui.add_space(8.0);
            }

            // If a vehicle has raw TB docs (e.g. timing gears `GR`) without a structured procedure candidate, display them!
            if procedures.is_empty() {
                for doc in tb_docs {
                    egui::Frame::new()
                        .fill(pal.panel_bg)
                        .stroke(Stroke::new(1.2, pal.frame_border))
                        .corner_radius(CornerRadius::same(3))
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            render_doc_body(ui, pal, doc, "", actions);
                        });
                    ui.add_space(8.0);
                }
            }
        });
}

fn render_timing_interval_box(ui: &mut Ui, pal: &Palette, iv: &Value) {
    let policy = iv
        .get("intervalPolicy")
        .and_then(Value::as_str)
        .unwrap_or("");
    egui::Frame::new()
        .fill(pal.accordion_open_bg)
        .stroke(Stroke::new(1.0, pal.frame_border))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(tr!("Replacement Interval:"))
                        .strong()
                        .color(pal.accent_blue),
                );
                if !policy.is_empty() {
                    badge_pill(ui, policy, pal.banner_bg, pal.banner_fg);
                }
                if let Some(entries) = iv.get("intervals").and_then(Value::as_array) {
                    for ent in entries {
                        let mut parts = Vec::new();
                        if let Some(km) = ent.get("distanceKm").and_then(Value::as_i64) {
                            parts.push(format!("{km} km"));
                        }
                        if let Some(mi) = ent.get("distanceMiles").and_then(Value::as_i64) {
                            parts.push(format!("{mi} mi"));
                        }
                        if let Some(m) = ent.get("months").and_then(Value::as_i64) {
                            parts.push(tr_format!("{m} months", m = m));
                        }
                        if let Some(sev) = ent.get("duty").and_then(Value::as_str) {
                            parts.push(format!("({sev})"));
                        }
                        if !parts.is_empty() {
                            badge_pill(ui, &parts.join(" / "), pal.zebra_cream, pal.text_primary);
                        }
                    }
                }
                if let Some(notes) = iv.get("notes").and_then(Value::as_str) {
                    if !notes.is_empty() {
                        ui.label(RichText::new(notes).size(12.5));
                    }
                }
            });
        });
}
