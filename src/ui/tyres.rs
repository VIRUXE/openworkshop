use crate::data::models::{DocView, TpRecord};
use crate::theme::Palette;
use crate::ui::common::UiAction;
use crate::ui::doc_reader::{show_doc_list_reader, DocReaderState};
use egui::{CornerRadius, RichText, ScrollArea, Stroke, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TyreSubTab {
    #[default]
    Pressures,
    Tpms,
}

#[derive(Default)]
pub struct TyresState {
    pub active_tab: TyreSubTab,
    pub tpms_reader: DocReaderState,
}

pub fn show_tyres_module(
    ui: &mut Ui,
    pal: &Palette,
    tp_records: &[TpRecord],
    tpms_docs: &[DocView],
    state: &mut TyresState,
    actions: &mut Vec<UiAction>,
) {
    ui.horizontal(|ui| {
        ui.selectable_value(
            &mut state.active_tab,
            TyreSubTab::Pressures,
            RichText::new(tr_format!("Tyre Pressures ({})", tp_records.len())).strong(),
        );
        ui.selectable_value(
            &mut state.active_tab,
            TyreSubTab::Tpms,
            RichText::new(tr_format!("TPMS Procedures ({})", tpms_docs.len())).strong(),
        );
    });
    ui.add_space(4.0);

    match state.active_tab {
        TyreSubTab::Pressures => {
            if tp_records.is_empty() {
                ui.label(
                    RichText::new(tr!("No tyre pressure tables linked to this vehicle."))
                        .color(pal.text_muted),
                );
                return;
            }
            ScrollArea::vertical()
                .id_salt("tp_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for rec in tp_records {
                        egui::Frame::new()
                            .fill(pal.panel_bg)
                            .stroke(Stroke::new(1.2, pal.button_border))
                            .corner_radius(CornerRadius::same(3))
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{}  ({})",
                                            rec.model_desc, rec.year
                                        ))
                                        .strong()
                                        .size(14.5)
                                        .color(pal.accent_blue),
                                    );
                                    ui.label(
                                        RichText::new(format!("TP #{}", rec.key))
                                            .size(12.0)
                                            .color(pal.text_muted),
                                    );
                                });
                                ui.add_space(4.0);

                                let w = ui.available_width().max(520.0);
                                let c_tyre = w * 0.24;
                                let c_rim = w * 0.12;
                                let c_sub = w * 0.16;
                                let c_p = ((w - c_tyre - c_rim - c_sub) / 4.0).max(75.0);

                                // Header bar
                                egui::Frame::new()
                                    .fill(pal.accordion_open_bg)
                                    .stroke(Stroke::new(1.0, pal.frame_border))
                                    .inner_margin(egui::Margin::symmetric(6, 4))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            cell_hdr(ui, tr!("Tyre size"), c_tyre, pal);
                                            cell_hdr(ui, tr!("Rim"), c_rim, pal);
                                            cell_hdr(ui, tr!("Variant"), c_sub, pal);
                                            cell_hdr(ui, tr!("Front (bar / psi)"), c_p, pal);
                                            cell_hdr(ui, tr!("Rear (bar / psi)"), c_p, pal);
                                            cell_hdr(ui, tr!("Laden Front"), c_p, pal);
                                            cell_hdr(ui, tr!("Laden Rear"), c_p, pal);
                                        });
                                    });

                                let mut row_idx = 0usize;
                                for opt in &rec.options {
                                    if opt.submodels.is_empty() {
                                        let bg = if row_idx % 2 == 0 {
                                            pal.zebra_cyan
                                        } else {
                                            pal.zebra_cream
                                        };
                                        row_idx += 1;
                                        egui::Frame::new()
                                            .fill(bg)
                                            .inner_margin(egui::Margin::symmetric(6, 4))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    cell_val(ui, &opt.tyre_size, c_tyre, true, pal);
                                                    cell_val(ui, &opt.rim_size, c_rim, false, pal);
                                                    cell_val(ui, tr!("Standard"), c_sub, false, pal);
                                                    cell_val(ui, "-", c_p, false, pal);
                                                    cell_val(ui, "-", c_p, false, pal);
                                                    cell_val(ui, "-", c_p, false, pal);
                                                    cell_val(ui, "-", c_p, false, pal);
                                                });
                                            });
                                    } else {
                                        for sm in &opt.submodels {
                                            let bg = if row_idx % 2 == 0 {
                                                pal.zebra_cyan
                                            } else {
                                                pal.zebra_cream
                                            };
                                            row_idx += 1;
                                            egui::Frame::new()
                                                .fill(bg)
                                                .inner_margin(egui::Margin::symmetric(6, 4))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        cell_val(
                                                            ui,
                                                            &opt.tyre_size,
                                                            c_tyre,
                                                            true,
                                                            pal,
                                                        );
                                                        cell_val(
                                                            ui,
                                                            &opt.rim_size,
                                                            c_rim,
                                                            false,
                                                            pal,
                                                        );
                                                        let sub_name = if sm.name.is_empty() {
                                                            tr!("Standard")
                                                        } else {
                                                            &sm.name
                                                        };
                                                        cell_val(ui, sub_name, c_sub, false, pal);
                                                        cell_val(
                                                            ui,
                                                            dash(&sm.front),
                                                            c_p,
                                                            true,
                                                            pal,
                                                        );
                                                        cell_val(
                                                            ui,
                                                            dash(&sm.rear),
                                                            c_p,
                                                            true,
                                                            pal,
                                                        );
                                                        cell_val(
                                                            ui,
                                                            dash(&sm.laden_front),
                                                            c_p,
                                                            false,
                                                            pal,
                                                        );
                                                        cell_val(
                                                            ui,
                                                            dash(&sm.laden_rear),
                                                            c_p,
                                                            false,
                                                            pal,
                                                        );
                                                    });
                                                });
                                        }
                                    }
                                }
                            });
                        ui.add_space(8.0);
                    }
                });
        }
        TyreSubTab::Tpms => {
            show_doc_list_reader(
                ui,
                pal,
                tpms_docs,
                &[],
                tr!("Tyre Pressure Monitoring System (TPMS)"),
                &mut state.tpms_reader,
                actions,
            );
        }
    }
}

fn dash(s: &str) -> &str {
    let t = s.trim();
    if t.is_empty() { "-" } else { t }
}

fn cell_hdr(ui: &mut Ui, txt: &str, w: f32, pal: &Palette) {
    ui.allocate_ui_with_layout(
        egui::vec2(w, 18.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.label(RichText::new(txt).strong().size(12.5).color(pal.text_primary));
        },
    );
}

fn cell_val(ui: &mut Ui, txt: &str, w: f32, bold: bool, pal: &Palette) {
    ui.allocate_ui_with_layout(
        egui::vec2(w, 18.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            let mut rt = RichText::new(txt).size(12.5).color(pal.text_primary);
            if bold {
                rt = rt.strong();
            }
            ui.label(rt);
        },
    );
}
