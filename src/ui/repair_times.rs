use crate::data::models::RtRecord;
use crate::theme::Palette;
use egui::{CornerRadius, RichText, ScrollArea, Stroke, Ui};
use std::collections::HashSet;

#[derive(Default)]
pub struct RepairTimesState {
    pub active_idx: usize,
    pub filter: String,
    pub selected_jobs: HashSet<(String, u32)>,
}

/// Renders the Repair Times labour-hour table + interactive Workshop Estimate Totalizer.
pub fn show_repair_times(
    ui: &mut Ui,
    pal: &Palette,
    records: &[RtRecord],
    hourly_rate: &mut f64,
    currency: &str,
    state: &mut RepairTimesState,
) {
    if records.is_empty() {
        ui.label(
            RichText::new(tr!("No repair times records linked to this vehicle.")).color(pal.text_muted),
        );
        return;
    }

    // Header strip: sheet switcher + search + estimate summary
    ui.horizontal_wrapped(|ui| {
        for (i, rec) in records.iter().enumerate() {
            let kind_lbl = if rec.root == "IncJobs" {
                tr!("Included Jobs")
            } else {
                tr!("Repair Times")
            };
            if ui
                .selectable_label(state.active_idx == i, format!("{kind_lbl} #{}", rec.key))
                .clicked()
            {
                state.active_idx = i;
            }
        }
        ui.separator();
        ui.label(tr!("Search job:"));
        ui.add(
            egui::TextEdit::singleline(&mut state.filter)
                .desired_width(220.0)
                .hint_text(tr!("e.g. clutch, timing belt, alternator...")),
        );
        if !state.filter.is_empty() && ui.button(tr!("Clear")).clicked() {
            state.filter.clear();
        }
    });

    ui.add_space(4.0);

    // Interactive Workshop Estimate Totalizer bar
    let mut total_hours = 0.0f64;
    let mut selected_count = 0usize;
    for rec in records {
        for item in &rec.items {
            if state.selected_jobs.contains(&(rec.key.clone(), item.item_id)) {
                selected_count += 1;
                if let Some(h) = item.hours {
                    total_hours += h;
                }
            }
        }
    }

    egui::Frame::new()
        .fill(pal.accordion_open_bg)
        .stroke(Stroke::new(1.0, pal.frame_border))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(tr_format!("Workshop Estimate: {selected_count} job(s)", selected_count = selected_count))
                        .strong()
                        .color(pal.accent_blue),
                );
                ui.separator();
                ui.label(
                    RichText::new(tr_format!("Total Labour: {total_hours} hrs", total_hours = crate::pt_pt::decimal(total_hours)))
                        .strong()
                        .size(14.0),
                );
                ui.separator();
                ui.label(tr!("Rate:"));
                ui.add(
                    egui::DragValue::new(hourly_rate)
                        .range(0.0..=500.0)
                        .speed(1.0)
                        .prefix(currency)
                        .suffix(tr!("/hr")),
                );
                ui.separator();
                ui.label(
                    RichText::new(tr_format!("Est. Total: {currency}{}", crate::pt_pt::decimal(total_hours * *hourly_rate), currency = currency))
                        .strong()
                        .size(14.5)
                        .color(pal.ok_green),
                );
                if selected_count > 0 && ui.button(tr!("Reset Estimate")).clicked() {
                    state.selected_jobs.clear();
                }
            });
        });

    ui.add_space(4.0);

    let rec = records
        .get(state.active_idx)
        .unwrap_or(&records[0]);
    if !rec.model_hint.is_empty() {
        ui.label(
            RichText::new(tr_format!("Reference: {} (ADB #{})", rec.model_hint, rec.key))
                .size(12.0)
                .color(pal.text_muted),
        );
    }

    let q = state.filter.trim().to_lowercase();
    let avail_w = ui.available_width().max(480.0);

    ScrollArea::vertical()
        .id_salt(("rt_scroll", &rec.key))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::new()
                .fill(pal.panel_bg)
                .stroke(Stroke::new(1.0, pal.button_border))
                .inner_margin(egui::Margin::same(1))
                .show(ui, |ui| {
                    let mut shown = 0usize;
                    for item in &rec.items {
                        if !q.is_empty()
                            && !item.label.to_lowercase().contains(&q)
                            && !item.right.to_lowercase().contains(&q)
                            && !item.value.to_lowercase().contains(&q)
                        {
                            continue;
                        }
                        let key = (rec.key.clone(), item.item_id);
                        let mut checked = state.selected_jobs.contains(&key);
                        let bg = if checked {
                            pal.warn_bg
                        } else if shown % 2 == 0 {
                            pal.zebra_cyan
                        } else {
                            pal.zebra_cream
                        };
                        shown += 1;

                        egui::Frame::new()
                            .fill(bg)
                            .inner_margin(egui::Margin::symmetric(8, 3))
                            .show(ui, |ui| {
                                ui.set_min_width((avail_w - 28.0).max(320.0));
                                ui.horizontal(|ui| {
                                    if item.hours.is_some() {
                                        if ui.checkbox(&mut checked, "").changed() {
                                            if checked {
                                                state.selected_jobs.insert(key);
                                            } else {
                                                state.selected_jobs.remove(&key);
                                            }
                                        }
                                    } else {
                                        ui.add_space(22.0);
                                    }

                                    ui.allocate_ui_with_layout(
                                        egui::vec2((avail_w - 220.0).max(200.0), 18.0),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new(&item.label)
                                                    .size(13.0)
                                                    .color(pal.text_primary),
                                            );
                                            if !item.right.is_empty() {
                                                ui.label(
                                                    RichText::new(format!("({})", item.right))
                                                        .size(12.0)
                                                        .color(pal.text_muted),
                                                );
                                            }
                                        },
                                    );

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let hrs_txt = if let Some(h) = item.hours {
                                                format!("{} h", crate::pt_pt::decimal(h))
                                            } else {
                                                item.value.clone()
                                            };
                                            ui.label(
                                                RichText::new(hrs_txt)
                                                    .strong()
                                                    .monospace()
                                                    .size(13.0)
                                                    .color(if checked {
                                                        pal.warn_fg
                                                    } else {
                                                        pal.accent_blue
                                                    }),
                                            );
                                        },
                                    );
                                });
                            });
                    }
                    if shown == 0 {
                        ui.label(
                            RichText::new(tr!("No repair time operations match your filter."))
                                .color(pal.text_muted),
                        );
                    }
                });
        });
}
