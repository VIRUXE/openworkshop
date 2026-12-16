use crate::data::models::{ResolvedFieldLabel, TdSheetRecord};
use crate::data::Catalog;
use crate::theme::Palette;
use crate::ui::common::{badge_pill, render_rich_text, warning_triangle_button, workshop_accordion_bar, UiAction};
use egui::{Color32, CornerRadius, RichText, ScrollArea, Stroke, Ui};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TechSubTab {
    #[default]
    Sheet,
    TorqueSpecs,
    FluidSpecs,
}

#[derive(Default)]
pub struct TechDataState {
    pub active_tab: TechSubTab,
    pub active_sheet_idx: usize,
    pub filter: String,
    pub expand_all: bool,
    pub open_groups: HashSet<String>,
    pub open_notes: HashSet<(String, u32)>,
}

/// Renders the Technical Data (or Wheel Alignment) view:
/// collapsible yellow-arrow sections, pale cyan/cream zebra rows, right-aligned unit + ":",
/// bold values, clickable yellow warning triangles for inline notes, and clickable [GRef] diagrams.
pub fn show_tech_data(
    ui: &mut Ui,
    pal: &Palette,
    cat: &Catalog,
    is_wa: bool,
    sheets: &[TdSheetRecord],
    torque_records: &[Value],
    fluid_records: &[Value],
    state: &mut TechDataState,
    actions: &mut Vec<UiAction>,
) {
    // Sub-tabs + filter strip
    ui.horizontal(|ui| {
        if !is_wa {
            ui.selectable_value(
                &mut state.active_tab,
                TechSubTab::Sheet,
                RichText::new(tr_format!("Technical Data ({})", sheets.len())).strong(),
            );
            ui.selectable_value(
                &mut state.active_tab,
                TechSubTab::TorqueSpecs,
                RichText::new(tr_format!("Torque Specs ({})", torque_records.len())).strong(),
            );
            ui.selectable_value(
                &mut state.active_tab,
                TechSubTab::FluidSpecs,
                RichText::new(tr_format!("Fluid Specs ({})", fluid_records.len())).strong(),
            );
            ui.separator();
        } else {
            ui.label(
                RichText::new(tr_format!("Wheel Alignment Data ({} sheet(s))", sheets.len()))
                    .strong()
                    .color(pal.accent_blue),
            );
            ui.separator();
        }

        if sheets.len() > 1 && (is_wa || state.active_tab == TechSubTab::Sheet) {
            for (idx, s) in sheets.iter().enumerate() {
                if ui
                    .selectable_label(state.active_sheet_idx == idx, tr_format!("Sheet #{}", s.key))
                    .clicked()
                {
                    state.active_sheet_idx = idx;
                }
            }
            ui.separator();
        }

        ui.label(tr!("Filter:"));
        ui.add(
            egui::TextEdit::singleline(&mut state.filter)
                .desired_width(210.0)
                .hint_text(tr!("Search label, value or note...")),
        );
        if !state.filter.is_empty() && ui.button(tr!("Clear")).clicked() {
            state.filter.clear();
        }
    });
    ui.add_space(4.0);

    if is_wa || state.active_tab == TechSubTab::Sheet {
        let Some(sheet) = sheets.get(state.active_sheet_idx).or_else(|| sheets.first()) else {
            ui.label(
                RichText::new(tr!("No technical sheet records linked to this vehicle."))
                    .color(pal.text_muted),
            );
            return;
        };
        show_sheet_accordion(ui, pal, cat, sheet, state, actions);
    } else if state.active_tab == TechSubTab::TorqueSpecs {
        show_torque_specs(ui, pal, torque_records, &state.filter);
    } else {
        show_fluid_specs(ui, pal, fluid_records, &state.filter);
    }
}

fn show_sheet_accordion(
    ui: &mut Ui,
    pal: &Palette,
    cat: &Catalog,
    sheet: &TdSheetRecord,
    state: &mut TechDataState,
    actions: &mut Vec<UiAction>,
) {
    let (labels, group_order) = cat.labels_for_root(&sheet.root);
    let q = state.filter.trim().to_lowercase();

    // Group items according to official section order
    let mut by_group: HashMap<String, Vec<(u32, &String, Option<&ResolvedFieldLabel>)>> =
        HashMap::new();
    for (&iid, val) in &sheet.items {
        let info = labels.get(&iid);
        let grp = info.map(|i| i.group.as_str()).unwrap_or(tr!("Other"));

        if !q.is_empty() {
            let lbl_match = info.is_some_and(|i| {
                i.label.to_lowercase().contains(&q)
                    || i.right.to_lowercase().contains(&q)
                    || i.group.to_lowercase().contains(&q)
            });
            let val_match = val.to_lowercase().contains(&q);
            let note_match = sheet.notes.get(&iid).is_some_and(|ns| {
                ns.iter().any(|n| {
                    n.name.to_lowercase().contains(&q)
                        || n.lines.iter().any(|l| l.to_lowercase().contains(&q))
                })
            });
            if !lbl_match && !val_match && !note_match {
                continue;
            }
        }

        by_group
            .entry(grp.to_string())
            .or_default()
            .push((iid, val, info));
    }

    let mut ordered_groups: Vec<String> = Vec::new();
    for g in &group_order {
        if by_group.contains_key(g) {
            ordered_groups.push(g.clone());
        }
    }
    let mut extra: Vec<String> = by_group
        .keys()
        .filter(|g| !ordered_groups.contains(g))
        .cloned()
        .collect();
    extra.sort();
    ordered_groups.extend(extra);

    // Default open the first group when first viewing a sheet
    if state.open_groups.is_empty() && !state.expand_all {
        if let Some(first) = ordered_groups.first() {
            state.open_groups.insert(first.clone());
        }
    }

    ScrollArea::vertical()
        .id_salt(("td_sheet_scroll", &sheet.key))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Top tr!("Complete data list") bar
            let total_rows: usize = by_group.values().map(Vec::len).sum();
            if workshop_accordion_bar(
                ui,
                pal,
                tr!("Complete data list"),
                Some(total_rows),
                state.expand_all,
                true,
            ) {
                state.expand_all = !state.expand_all;
            }
            ui.add_space(3.0);

            if ordered_groups.is_empty() {
                ui.label(RichText::new(tr!("No matching technical items.")).color(pal.text_muted));
                return;
            }

            let avail_w = (ui.available_width() - 16.0).max(500.0);
            let col_label_w = avail_w * 0.42;
            let col_unit_w = avail_w * 0.17;

            for grp in &ordered_groups {
                let rows = &by_group[grp];
                let is_open = state.expand_all || !q.is_empty() || state.open_groups.contains(grp);
                if workshop_accordion_bar(ui, pal, grp, Some(rows.len()), is_open, false) {
                    if state.open_groups.contains(grp) {
                        state.open_groups.remove(grp);
                    } else {
                        state.open_groups.insert(grp.clone());
                    }
                }

                if is_open {
                    egui::Frame::new()
                        .fill(pal.zebra_cream)
                        .stroke(Stroke::new(1.0, pal.button_border))
                        .inner_margin(egui::Margin::same(1))
                        .show(ui, |ui| {
                            ui.set_min_width(avail_w);
                            for (row_idx, &(iid, val, info)) in rows.iter().enumerate() {
                                let row_bg = if row_idx % 2 == 0 {
                                    pal.zebra_cyan
                                } else {
                                    pal.zebra_cream
                                };
                                let notes = sheet.notes.get(&iid);
                                let note_key = (sheet.key.clone(), iid);
                                let note_open =
                                    state.open_notes.contains(&note_key) || (!q.is_empty() && notes.is_some());

                                egui::Frame::new()
                                    .fill(row_bg)
                                    .inner_margin(egui::Margin::symmetric(8, 3))
                                    .show(ui, |ui| {
                                        ui.set_min_width(avail_w - 18.0);
                                        ui.horizontal(|ui| {
                                            // Left: Official label (fixed column width so every ':' aligns!)
                                            ui.allocate_ui_with_layout(
                                                egui::vec2(col_label_w, 19.0),
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| {
                                                    ui.set_min_width(col_label_w);
                                                    ui.set_max_width(col_label_w);
                                                    let lbl = info
                                                        .map(|i| i.label.as_str())
                                                        .unwrap_or(tr!("Unmapped item"));
                                                    let resp = ui.label(
                                                        RichText::new(lbl)
                                                            .size(13.0)
                                                            .color(pal.text_primary),
                                                    );
                                                    resp.on_hover_text(tr_format!("ITEM #{iid}", iid = iid));
                                                },
                                            );

                                            // Middle: Right-aligned unit / qualifier + ":"
                                            ui.allocate_ui_with_layout(
                                                egui::vec2(col_unit_w, 19.0),
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.set_min_width(col_unit_w);
                                                    ui.set_max_width(col_unit_w);
                                                    let unit = info
                                                        .map(|i| i.right.as_str())
                                                        .unwrap_or("");
                                                    let txt = if unit.is_empty() {
                                                        ":".to_string()
                                                    } else {
                                                        format!("{unit} :")
                                                    };
                                                    ui.label(
                                                        RichText::new(txt)
                                                            .size(12.5)
                                                            .color(pal.text_muted),
                                                    );
                                                },
                                            );

                                            ui.add_space(8.0);

                                            // Right: Bold value + [GRef] chips + clickable warning triangle for TDNOTES
                                            render_rich_text(
                                                ui,
                                                pal,
                                                val,
                                                true,
                                                Some(&sheet.key),
                                                false,
                                                actions,
                                            );

                                            if let Some(nlist) = notes {
                                                let tip = tr_format!(
                                                    "{} note(s): {} - click to toggle",
                                                    nlist.len(),
                                                    nlist
                                                        .first()
                                                        .map(|n| n.name.as_str())
                                                        .unwrap_or(tr!("Technical note"))
                                                );
                                                if warning_triangle_button(ui, &tip) {
                                                    if state.open_notes.contains(&note_key) {
                                                        state.open_notes.remove(&note_key);
                                                    } else {
                                                        state.open_notes.insert(note_key.clone());
                                                    }
                                                }
                                            }
                                        });

                                        // Inline expanded TDNOTES drawer
                                        if note_open {
                                            if let Some(nlist) = notes {
                                                ui.add_space(3.0);
                                                for note in nlist {
                                                    egui::Frame::new()
                                                        .fill(pal.warn_bg)
                                                        .stroke(Stroke::new(1.0, pal.warn_border))
                                                        .corner_radius(CornerRadius::same(3))
                                                        .inner_margin(egui::Margin::symmetric(8, 5))
                                                        .show(ui, |ui| {
                                                            ui.label(
                                                                RichText::new(tr_format!(
                                                                    "Note {}#{} - {}",
                                                                    note.chunk_key,
                                                                    note.note_id,
                                                                    note.name
                                                                ))
                                                                .strong()
                                                                .size(12.5)
                                                                .color(pal.warn_fg),
                                                            );
                                                            for line in &note.lines {
                                                                render_rich_text(
                                                                    ui,
                                                                    pal,
                                                                    line,
                                                                    false,
                                                                    Some(&note.chunk_key),
                                                                    false,
                                                                    actions,
                                                                );
                                                            }
                                                        });
                                                }
                                            }
                                        }
                                    });
                            }
                        });
                    ui.add_space(4.0);
                }
            }
        });
}

fn show_torque_specs(ui: &mut Ui, pal: &Palette, records: &[Value], filter: &str) {
    if records.is_empty() {
        ui.label(
            RichText::new(tr!("No structured torque specification candidates linked (check Technical Data sheet for raw torque values)."))
                .color(pal.text_muted),
        );
        return;
    }
    let q = filter.trim().to_lowercase();
    let mut grouped: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for rec in records {
        let loc = rec
            .get("location")
            .and_then(Value::as_str)
            .unwrap_or(tr!("General tightening torques"))
            .to_string();
        let fast = rec.get("fastener").and_then(Value::as_str).unwrap_or("");
        if !q.is_empty()
            && !loc.to_lowercase().contains(&q)
            && !fast.to_lowercase().contains(&q)
        {
            continue;
        }
        grouped.entry(loc).or_default().push(rec);
    }

    ScrollArea::vertical().id_salt("torque_scroll").show(ui, |ui| {
        for (loc, list) in grouped {
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!("{loc} ({})", list.len()))
                    .strong()
                    .size(14.5)
                    .color(pal.accent_blue),
            );
            egui::Frame::new()
                .fill(pal.panel_bg)
                .stroke(Stroke::new(1.0, pal.button_border))
                .inner_margin(egui::Margin::same(1))
                .show(ui, |ui| {
                    for (i, rec) in list.iter().enumerate() {
                        let bg = if i % 2 == 0 {
                            pal.zebra_cyan
                        } else {
                            pal.zebra_cream
                        };
                        let fastener = rec.get("fastener").and_then(Value::as_str).unwrap_or(tr!("Fastener"));
                        let method = rec.get("method").and_then(Value::as_str).unwrap_or("torque");
                        let reuse = rec.get("reuse").and_then(Value::as_str).unwrap_or("");
                        let thread = rec.get("threadCondition").and_then(Value::as_str).unwrap_or("");
                        let stages = rec
                            .get("rawValue")
                            .and_then(Value::as_str)
                            .map(str::to_string)
                            .unwrap_or_else(|| format_torque_stages(rec.get("stages")));

                        egui::Frame::new()
                            .fill(bg)
                            .inner_margin(egui::Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(fastener).strong().size(13.0));
                                    badge_pill(ui, method, pal.accordion_open_bg, pal.accent_blue);
                                    if reuse.eq_ignore_ascii_case("replace") {
                                        badge_pill(ui, tr!("REPLACE BOLTS"), pal.badge_red, Color32::WHITE);
                                    }
                                    ui.label(RichText::new(&stages).strong().size(13.0));
                                    if !thread.is_empty() {
                                        ui.label(
                                            RichText::new(format!("({thread})"))
                                                .size(12.0)
                                                .color(pal.text_muted),
                                        );
                                    }
                                });
                            });
                    }
                });
        }
    });
}

fn format_torque_stages(stages: Option<&Value>) -> String {
    let Some(arr) = stages.and_then(Value::as_array) else {
        return String::new();
    };
    arr.iter()
        .enumerate()
        .map(|(i, st)| {
            let n = st.get("stage").and_then(Value::as_i64).unwrap_or((i + 1) as i64);
            let mut parts = Vec::new();
            if let Some(t) = st.get("torqueNm") {
                if let Some(v) = t.get("value") {
                    parts.push(format!("{v} Nm"));
                } else if t.is_number() {
                    parts.push(format!("{t} Nm"));
                }
            }
            if let Some(a) = st.get("angleDeg") {
                if let Some(v) = a.get("value") {
                    parts.push(format!("+{v}°"));
                } else if a.is_number() {
                    parts.push(format!("+{a}°"));
                }
            }
            format!("{n}: {}", parts.join(" "))
        })
        .collect::<Vec<_>>()
        .join("  →  ")
}

fn show_fluid_specs(ui: &mut Ui, pal: &Palette, records: &[Value], filter: &str) {
    if records.is_empty() {
        ui.label(
            RichText::new(tr!("No structured fluid specification candidates linked (check Technical Data sheet for full lubricants & capacities)."))
                .color(pal.text_muted),
        );
        return;
    }
    let q = filter.trim().to_lowercase();
    let mut grouped: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for rec in records {
        let sys = rec
            .get("system")
            .and_then(Value::as_str)
            .unwrap_or(tr!("Fluid"))
            .to_string();
        if !q.is_empty() && !rec.to_string().to_lowercase().contains(&q) {
            continue;
        }
        grouped.entry(sys).or_default().push(rec);
    }

    ScrollArea::vertical().id_salt("fluid_scroll").show(ui, |ui| {
        for (sys, list) in grouped {
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!("{sys} ({})", list.len()))
                    .strong()
                    .size(14.5)
                    .color(pal.accent_blue),
            );
            for (i, rec) in list.iter().enumerate() {
                let bg = if i % 2 == 0 {
                    pal.zebra_cyan
                } else {
                    pal.zebra_cream
                };
                egui::Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(1.0, pal.button_border))
                    .inner_margin(egui::Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        let item_lbl = rec
                            .get("itemLabel")
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        let raw_val = rec.get("value").and_then(Value::as_str).unwrap_or("");
                        if !item_lbl.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(format!("{item_lbl}:")).color(pal.text_muted));
                                ui.label(RichText::new(raw_val).strong().size(13.0));
                            });
                            return;
                        }
                        let visc = rec
                            .get("viscosityGrade")
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        ui.horizontal_wrapped(|ui| {
                            if !visc.is_empty() {
                                badge_pill(ui, visc, pal.accent_blue, Color32::WHITE);
                            }
                            if let Some(apps) = rec.get("approvals").and_then(Value::as_array) {
                                for ap in apps {
                                    let code = ap
                                        .get("code")
                                        .and_then(Value::as_str)
                                        .or_else(|| ap.as_str())
                                        .unwrap_or("");
                                    if !code.is_empty() {
                                        badge_pill(ui, code, pal.warn_bg, pal.warn_fg);
                                    }
                                }
                            }
                        });
                        if let Some(caps) = rec.get("capacities").and_then(Value::as_array) {
                            for cap in caps {
                                let cond = cap
                                    .get("condition")
                                    .and_then(Value::as_str)
                                    .unwrap_or(tr!("Capacity"));
                                let amt = cap
                                    .get("amount")
                                    .and_then(|a| {
                                        let v = a.get("value").map(|x| x.to_string()).unwrap_or_default();
                                        let u = a.get("unit").and_then(Value::as_str).unwrap_or("L");
                                        Some(format!("{} {u}", v.trim_matches('"')))
                                    })
                                    .unwrap_or_default();
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("{cond}:")).color(pal.text_muted));
                                    ui.label(RichText::new(amt).strong());
                                });
                            }
                        }
                    });
                ui.add_space(3.0);
            }
        }
    });
}
