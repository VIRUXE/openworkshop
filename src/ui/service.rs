use crate::data::models::{DocView, ServiceScheduleRecord};
use crate::data::Catalog;
use crate::theme::Palette;
use crate::ui::common::{badge_pill, workshop_accordion_bar, UiAction};
use crate::ui::doc_reader::{show_doc_list_reader, DocReaderState};
use egui::{CornerRadius, RichText, ScrollArea, Stroke, Ui};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServiceSubTab {
    #[default]
    Schedules,
    IndicatorReset,
    SummarySheets,
}

#[derive(Default)]
pub struct ServiceState {
    pub active_tab: ServiceSubTab,
    pub active_sched_idx: usize,
    pub filter: String,
    pub open_seqs: HashSet<String>,
    pub si_reader: DocReaderState,
    pub sgsum_reader: DocReaderState,
}

pub fn show_service_module(
    ui: &mut Ui,
    pal: &Palette,
    cat: &Catalog,
    schedules: &[ServiceScheduleRecord],
    si_docs: &[DocView],
    sgsum_docs: &[DocView],
    state: &mut ServiceState,
    actions: &mut Vec<UiAction>,
) {
    ui.horizontal(|ui| {
        ui.selectable_value(
            &mut state.active_tab,
            ServiceSubTab::Schedules,
            RichText::new(tr_format!("Service Schedules ({})", schedules.len())).strong(),
        );
        ui.selectable_value(
            &mut state.active_tab,
            ServiceSubTab::IndicatorReset,
            RichText::new(tr_format!("Service Indicator Reset ({})", si_docs.len())).strong(),
        );
        if !sgsum_docs.is_empty() {
            ui.selectable_value(
                &mut state.active_tab,
                ServiceSubTab::SummarySheets,
                RichText::new(tr_format!("Summary Sheets ({})", sgsum_docs.len())).strong(),
            );
        }
        if state.active_tab == ServiceSubTab::Schedules {
            ui.separator();
            if schedules.len() > 1 {
                for (i, sc) in schedules.iter().enumerate() {
                    if ui
                        .selectable_label(state.active_sched_idx == i, &sc.key)
                        .clicked()
                    {
                        state.active_sched_idx = i;
                    }
                }
                ui.separator();
            }
            ui.label(tr!("Filter task:"));
            ui.add(
                egui::TextEdit::singleline(&mut state.filter)
                    .desired_width(200.0)
                    .hint_text(tr!("e.g. engine oil, brake fluid...")),
            );
        }
    });
    ui.add_space(4.0);

    match state.active_tab {
        ServiceSubTab::Schedules => {
            let Some(sched) = schedules
                .get(state.active_sched_idx)
                .or_else(|| schedules.first())
            else {
                ui.label(
                    RichText::new(tr!("No service schedules linked to this vehicle."))
                        .color(pal.text_muted),
                );
                return;
            };
            show_schedule_detail(ui, pal, cat, sched, state);
        }
        ServiceSubTab::IndicatorReset => {
            show_doc_list_reader(
                ui,
                pal,
                si_docs,
                &[],
                tr!("Service Indicator Reset"),
                &mut state.si_reader,
                actions,
            );
        }
        ServiceSubTab::SummarySheets => {
            show_doc_list_reader(
                ui,
                pal,
                sgsum_docs,
                &[],
                tr!("Service Summary Sheets"),
                &mut state.sgsum_reader,
                actions,
            );
        }
    }
}

fn show_schedule_detail(
    ui: &mut Ui,
    pal: &Palette,
    cat: &Catalog,
    sched: &ServiceScheduleRecord,
    state: &mut ServiceState,
) {
    let q = state.filter.trim().to_lowercase();

    // Auto-expand first interval sequence on initial view
    if state.open_seqs.is_empty() {
        if let Some(first) = sched.services.first() {
            state.open_seqs.insert(format!("{}:0", first.seq));
        }
    }

    ScrollArea::vertical()
        .id_salt(("sgint_scroll", &sched.key))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (idx, srv) in sched.services.iter().enumerate() {
                let ops = sched.operations.get(&srv.seq);
                let matching_ops: Vec<_> = ops
                    .map(|list| {
                        list.iter()
                            .filter(|op| {
                                q.is_empty()
                                    || op.op_text.to_lowercase().contains(&q)
                                    || op
                                        .note
                                        .as_deref()
                                        .is_some_and(|n| n.to_lowercase().contains(&q))
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                if !q.is_empty() && matching_ops.is_empty() {
                    continue;
                }

                let mut header_parts = Vec::new();
                if !srv.kms.is_empty() && srv.kms != "0" {
                    header_parts.push(format!("{} km", srv.kms));
                }
                if !srv.miles.is_empty() && srv.miles != "0" {
                    header_parts.push(tr_format!("{} miles", srv.miles));
                }
                if !srv.months.is_empty() && srv.months != "0" {
                    if let Some(ref tmpl) = srv.disp_str_text {
                        header_parts.push(tmpl.replace("%s", &srv.months));
                    } else {
                        header_parts.push(tr_format!("{} months", srv.months));
                    }
                }
                if !srv.hours.is_empty() && srv.hours != "0" {
                    header_parts.push(tr_format!("{} hrs", srv.hours));
                }
                if header_parts.is_empty() {
                    header_parts.push(tr_format!("Service Seq {}", srv.seq));
                }
                let mut title = header_parts.join(" / ");
                if let Some(ref vt) = srv.var_text {
                    title.push_str(&format!("  -  {vt}"));
                }
                if !srv.std_time.is_empty() && srv.std_time != "0" {
                    title.push_str(&tr_format!("   [Std time: {} h]", srv.std_time));
                }
                if srv.add_serv == "1" {
                    title.push_str(tr!("  (Additional Service)"));
                }

                let seq_key = format!("{}:{idx}", srv.seq);
                let is_open = !q.is_empty() || state.open_seqs.contains(&seq_key);

                if workshop_accordion_bar(
                    ui,
                    pal,
                    &title,
                    Some(matching_ops.len()),
                    is_open,
                    srv.add_serv != "1",
                ) {
                    if state.open_seqs.contains(&seq_key) {
                        state.open_seqs.remove(&seq_key);
                    } else {
                        state.open_seqs.insert(seq_key.clone());
                    }
                }

                if is_open {
                    // Group operations by workshop phase 1..7 using op_ref prefix
                    let mut by_phase: BTreeMap<u32, Vec<_>> = BTreeMap::new();
                    for op in matching_ops {
                        let phase = op
                            .op_ref
                            .split('.')
                            .next()
                            .and_then(|p| p.parse::<u32>().ok())
                            .unwrap_or(99);
                        by_phase.entry(phase).or_default().push(op);
                    }

                    let row_w = (ui.available_width() - 20.0).max(400.0);
                    egui::Frame::new()
                        .fill(pal.panel_bg)
                        .stroke(Stroke::new(1.0, pal.button_border))
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.set_min_width(row_w);
                            if by_phase.is_empty() {
                                ui.label(
                                    RichText::new(tr!("No operation lines attached to this sequence."))
                                        .color(pal.text_muted),
                                );
                            }
                            for (phase_num, phase_ops) in by_phase {
                                let phase_title = cat
                                    .sg_phases
                                    .get(&phase_num)
                                    .map(|s| format!("{phase_num} · {s}"))
                                    .unwrap_or_else(|| tr_format!("Phase {phase_num}", phase_num = phase_num));
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(phase_title)
                                        .strong()
                                        .size(12.5)
                                        .color(pal.accent_blue),
                                );
                                for (row_i, op) in phase_ops.iter().enumerate() {
                                    let bg = if row_i % 2 == 0 {
                                        pal.zebra_cyan
                                    } else {
                                        pal.zebra_cream
                                    };
                                    egui::Frame::new()
                                        .fill(bg)
                                        .inner_margin(egui::Margin::symmetric(8, 3))
                                        .show(ui, |ui| {
                                            ui.set_min_width(row_w - 16.0);
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    RichText::new("☐")
                                                        .size(13.0)
                                                        .color(pal.text_muted),
                                                );
                                                ui.label(
                                                    RichText::new(&op.op_text)
                                                        .size(13.0)
                                                        .color(pal.text_primary),
                                                );
                                                if op.at_add_charge {
                                                    badge_pill(
                                                        ui,
                                                        tr!("▲ +charge"),
                                                        pal.warn_bg,
                                                        pal.warn_fg,
                                                    );
                                                }
                                            });
                                            if let Some(ref note) = op.note {
                                                egui::Frame::new()
                                                    .fill(pal.warn_bg)
                                                    .stroke(Stroke::new(0.8, pal.warn_border))
                                                    .corner_radius(CornerRadius::same(2))
                                                    .inner_margin(egui::Margin::symmetric(6, 2))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(tr_format!("Note: {note}", note = note))
                                                                .size(12.0)
                                                                .color(pal.warn_fg),
                                                        );
                                                    });
                                            }
                                        });
                                }
                            }
                        });
                    ui.add_space(5.0);
                }
            }
        });
}
