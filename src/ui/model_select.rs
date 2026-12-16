use crate::data::models::{EngineEntry, VehicleClass};
use crate::data::Catalog;
use crate::theme::Palette;
use egui::{Color32, CornerRadius, RichText, ScrollArea, Sense, Stroke, Ui, Vec2};

#[derive(Default)]
pub struct ModelSelectState {
    pub vehicle_class: VehicleClass,
    pub selected_year: Option<i32>,
    pub selected_man_id: Option<String>,
    pub selected_model_id: Option<String>,
    pub selected_engine_group: Option<String>,
    pub selected_mid: Option<String>,
    pub man_filter: String,
    pub model_filter: String,
}

pub enum ModelSelectAction {
    None,
    HighlightMid(String),
    ConfirmMid(String),
    OpenVehicleTypeModal,
}

impl ModelSelectState {
    /// Ensure a valid default selection (first manufacturer -> first model -> first engine).
    pub fn ensure_valid(&mut self, cat: &Catalog) {
        let mans = cat.manufacturers_for_filter(self.selected_year, self.vehicle_class);
        if self
            .selected_man_id
            .as_ref()
            .is_none_or(|id| !mans.iter().any(|m| &m.id == id))
        {
            self.selected_man_id = mans.first().map(|m| m.id.clone());
            self.selected_model_id = None;
            self.selected_engine_group = None;
        }

        if let Some(ref man_id) = self.selected_man_id {
            let mods = cat.models_for_filter(man_id, self.selected_year, self.vehicle_class);
            if self
                .selected_model_id
                .as_ref()
                .is_none_or(|id| !mods.iter().any(|m| &m.id == id))
            {
                self.selected_model_id = mods.first().map(|m| m.id.clone());
                self.selected_engine_group = None;
            }
        }

        if let Some(ref mod_id) = self.selected_model_id {
            let engs = cat.engines_for_filter(mod_id, self.selected_year, self.vehicle_class);
            let groups = distinct_engine_groups(&engs);
            if self
                .selected_engine_group
                .as_ref()
                .is_none_or(|g| !groups.iter().any(|(raw, _)| raw == g))
            {
                self.selected_engine_group = groups.first().map(|(raw, _)| raw.clone());
            }
            let variants: Vec<&EngineEntry> = engs
                .into_iter()
                .filter(|e| {
                    self.selected_engine_group
                        .as_deref()
                        .is_none_or(|g| e.name == g)
                })
                .collect();
            if self
                .selected_mid
                .as_ref()
                .is_none_or(|mid| !variants.iter().any(|e| &e.mid == mid))
            {
                self.selected_mid = variants.first().map(|e| e.mid.clone());
            }
        } else {
            self.selected_mid = None;
        }
    }

    pub fn jump_to_mid(&mut self, cat: &Catalog, mid: &str) {
        if let Some(e) = cat.engine(mid) {
            if !self.vehicle_class.matches_type(&e.vehicle_type) {
                self.vehicle_class = VehicleClass::All;
            }
            self.selected_year = None;
            self.selected_man_id = Some(e.man_id.clone());
            self.selected_model_id = Some(e.parent_id.clone());
            self.selected_engine_group = Some(e.name.clone());
            self.selected_mid = Some(e.mid.clone());
        }
    }
}

fn distinct_engine_groups(engs: &[&EngineEntry]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for e in engs {
        if !out.iter().any(|(raw, _)| raw == &e.name) {
            out.push((e.name.clone(), e.short_engine_name()));
        }
    }
    out
}

/// Renders the 4-column Model Selection screen + bottom Engine Code grid.
pub fn show_model_selection(
    ui: &mut Ui,
    pal: &Palette,
    cat: &Catalog,
    state: &mut ModelSelectState,
) -> ModelSelectAction {
    state.ensure_valid(cat);
    let prev_mid = state.selected_mid.clone();
    let mut confirmed_mid: Option<String> = None;

    // Enter key confirms the highlighted vehicle
    if !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        if let Some(ref mid) = state.selected_mid {
            confirmed_mid = Some(mid.clone());
        }
    }

    let mut open_vtype_modal = false;
    if state.vehicle_class != VehicleClass::All {
        egui::Frame::new()
            .fill(pal.accordion_open_bg)
            .stroke(Stroke::new(1.0, pal.frame_border))
            .corner_radius(CornerRadius::same(2))
            .inner_margin(egui::Margin::symmetric(10, 4))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr_format!(
                            "F8 Vehicle Type Filter: {} ({} engines)",
                            state.vehicle_class.label(),
                            cat.count_for_vehicle_class(state.vehicle_class)
                        ))
                        .strong()
                        .size(12.5)
                        .color(pal.accent_blue),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(tr!("Show All Vehicles")).clicked() {
                            state.vehicle_class = VehicleClass::All;
                            state.ensure_valid(cat);
                        }
                        if ui.small_button(tr!("Change (F8)...")).clicked() {
                            open_vtype_modal = true;
                        }
                    });
                });
            });
        ui.add_space(4.0);
    }
    if open_vtype_modal {
        return ModelSelectAction::OpenVehicleTypeModal;
    }

    let total_h = ui.available_height();
    let top_cols_h = (total_h * 0.67).max(240.0);
    let bottom_grid_h = (total_h - top_cols_h - 14.0).max(120.0);
    let avail_w = ui.available_width();

    // Column width proportions (Year 13%, Manufacturer 25%, Model range 36%, Engine 26%)
    let gap = 8.0;
    let w_year = ((avail_w - gap * 3.0) * 0.13).max(96.0);
    let w_man = ((avail_w - gap * 3.0) * 0.25).max(170.0);
    let w_mod = ((avail_w - gap * 3.0) * 0.36).max(220.0);
    let w_eng = (avail_w - gap * 3.0 - w_year - w_man - w_mod).max(160.0);

    // ------------------------------------------------------------------
    // Upper 4 framed listboxes
    // ------------------------------------------------------------------
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;

        // 1. Year column
        framed_column(ui, pal, tr!("Year"), w_year, top_cols_h, None, |ui| {
            ScrollArea::vertical()
                .id_salt("ms_year_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let all_sel = state.selected_year.is_none();
                    if list_row(
                        ui,
                        pal,
                        tr!("All Years"),
                        None,
                        all_sel,
                        pal.year_blue,
                        false,
                    )
                    .clicked()
                    {
                        state.selected_year = None;
                        state.ensure_valid(cat);
                    }
                    for &yr in &cat.years_desc {
                        let sel = state.selected_year == Some(yr);
                        if list_row(
                            ui,
                            pal,
                            &yr.to_string(),
                            None,
                            sel,
                            pal.year_blue,
                            false,
                        )
                        .clicked()
                        {
                            state.selected_year = Some(yr);
                            state.ensure_valid(cat);
                        }
                    }
                });
        });

        // 2. Manufacturer column
        let q_man = state.man_filter.trim().to_lowercase();
        let mut man_filter = state.man_filter.clone();
        framed_column(
            ui,
            pal,
            tr!("Manufacturer"),
            w_man,
            top_cols_h,
            Some(&mut man_filter),
            |ui| {
                let mans = cat.manufacturers_for_filter(state.selected_year, state.vehicle_class);
                ScrollArea::vertical()
                    .id_salt("ms_man_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for m in mans {
                            if !q_man.is_empty() && !m.search.contains(&q_man) {
                                continue;
                            }
                            let sel = state.selected_man_id.as_deref() == Some(m.id.as_str());
                            if list_row(ui, pal, &m.name, None, sel, pal.text_primary, false)
                                .clicked()
                            {
                                state.selected_man_id = Some(m.id.clone());
                                state.selected_model_id = None;
                                state.selected_engine_group = None;
                                state.model_filter.clear();
                                state.ensure_valid(cat);
                            }
                        }
                    });
            },
        );
        state.man_filter = man_filter;

        // 3. Model range column
        let q_mod = state.model_filter.trim().to_lowercase();
        let mut model_filter = state.model_filter.clone();
        framed_column(
            ui,
            pal,
            tr!("Model range"),
            w_mod,
            top_cols_h,
            Some(&mut model_filter),
            |ui| {
                let mods = state
                    .selected_man_id
                    .as_deref()
                    .map(|id| cat.models_for_filter(id, state.selected_year, state.vehicle_class))
                    .unwrap_or_default();
                ScrollArea::vertical()
                    .id_salt("ms_mod_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for m in mods {
                            if !q_mod.is_empty() && !m.search.contains(&q_mod) {
                                continue;
                            }
                            let span = match (m.min_yr, m.max_yr) {
                                (Some(a), Some(b)) => format!("({:02}-{:02})", a % 100, b % 100),
                                (Some(a), None) => format!("({:02}-)", a % 100),
                                _ => String::new(),
                            };
                            let sel = state.selected_model_id.as_deref() == Some(m.id.as_str());
                            let right_opt = if span.is_empty() {
                                None
                            } else {
                                Some(span.as_str())
                            };
                            if list_row(ui, pal, &m.name, right_opt, sel, pal.text_primary, false)
                                .clicked()
                            {
                                state.selected_model_id = Some(m.id.clone());
                                state.selected_engine_group = None;
                                state.ensure_valid(cat);
                            }
                        }
                    });
            },
        );
        state.model_filter = model_filter;

        // 4. Engine column
        framed_column(ui, pal, tr!("Engine"), w_eng, top_cols_h, None, |ui| {
            let engs = state
                .selected_model_id
                .as_deref()
                .map(|id| cat.engines_for_filter(id, state.selected_year, state.vehicle_class))
                .unwrap_or_default();
            let groups = distinct_engine_groups(&engs);
            ScrollArea::vertical()
                .id_salt("ms_eng_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (raw_grp, disp_grp) in groups {
                        let sel = state.selected_engine_group.as_deref() == Some(raw_grp.as_str());
                        let resp =
                            list_row(ui, pal, &disp_grp, None, sel, pal.text_primary, false);
                        if resp.clicked() {
                            state.selected_engine_group = Some(raw_grp.clone());
                            state.ensure_valid(cat);
                        }
                        if resp.double_clicked() {
                            state.selected_engine_group = Some(raw_grp);
                            state.ensure_valid(cat);
                            if let Some(ref mid) = state.selected_mid {
                                confirmed_mid = Some(mid.clone());
                            }
                        }
                    }
                });
        });
    });

    ui.add_space(8.0);

    // ------------------------------------------------------------------
    // Bottom Engine Code / Power / Tuned for / Year variant table
    // ------------------------------------------------------------------
    let variants: Vec<&EngineEntry> = state
        .selected_model_id
        .as_deref()
        .map(|id| cat.engines_for_filter(id, state.selected_year, state.vehicle_class))
        .unwrap_or_default()
        .into_iter()
        .filter(|e| {
            state
                .selected_engine_group
                .as_deref()
                .is_none_or(|g| e.name == g)
        })
        .collect();

    egui::Frame::new()
        .fill(pal.panel_bg)
        .stroke(Stroke::new(1.2, pal.button_border))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(avail_w - 14.0);
                ui.set_min_height(bottom_grid_h);
                ui.set_max_height(bottom_grid_h);
                let gw = ui.available_width();
                let c1 = gw * 0.24;
                let c2 = gw * 0.30;
                let c3 = gw * 0.28;
                let c4 = (gw - c1 - c2 - c3).max(80.0);

                // Table column headers
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    col_header(ui, pal, tr!("Engine code"), c1);
                    col_header(ui, pal, "kW (DIN hp) rpm", c2);
                    col_header(ui, pal, tr!("Tuned for"), c3);
                    col_header(ui, pal, tr!("Year"), c4);
                });
                ui.add_space(3.0);

                // Inner white listbox frame for variants
                let list_h = (ui.available_height() - 4.0).max(50.0);
                egui::Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .stroke(Stroke::new(1.0, pal.button_border))
                    .inner_margin(egui::Margin::same(2))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_min_width(gw - 6.0);
                            ui.set_min_height(list_h);
                            ui.set_max_height(list_h);
                            ScrollArea::vertical()
                                .id_salt("ms_variants_scroll")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if variants.is_empty() {
                                        ui.label(
                                            RichText::new(tr!("No matching engine variants for this filter."))
                                                .color(pal.text_muted),
                                        );
                                    }
                                    for eng in &variants {
                                        let sel = state.selected_mid.as_deref() == Some(eng.mid.as_str());
                                        let (rect, resp) = ui.allocate_exact_size(
                                            Vec2::new(ui.available_width().max(200.0), 23.0),
                                            Sense::click(),
                                        );
                                        let bg = if sel {
                                            pal.selection_bg
                                        } else if resp.hovered() {
                                            pal.button_hover_bg
                                        } else {
                                            ui.visuals().extreme_bg_color
                                        };
                                        let fg = if sel { pal.selection_fg } else { pal.text_primary };
                                        let p = ui.painter();
                                        p.rect_filled(rect, CornerRadius::ZERO, bg);
                                        p.rect_stroke(
                                            rect,
                                            CornerRadius::ZERO,
                                            Stroke::new(
                                                0.7,
                                                if sel {
                                                    Color32::from_rgb(10, 48, 120)
                                                } else {
                                                    pal.button_border.linear_multiply(0.45)
                                                },
                                            ),
                                            egui::StrokeKind::Inside,
                                        );

                                        let y_mid = rect.center().y;
                                        let x0 = rect.left() + 6.0;
                                        let font = egui::FontId::proportional(13.0);
                                        let ecode_txt = if eng.ecode.is_empty() {
                                            eng.mid.as_str()
                                        } else {
                                            eng.ecode.as_str()
                                        };
                                        p.text(
                                            egui::pos2(x0, y_mid),
                                            egui::Align2::LEFT_CENTER,
                                            ecode_txt,
                                            font.clone(),
                                            fg,
                                        );
                                        p.text(
                                            egui::pos2(x0 + c1, y_mid),
                                            egui::Align2::LEFT_CENTER,
                                            &eng.power,
                                            font.clone(),
                                            fg,
                                        );
                                        p.text(
                                            egui::pos2(x0 + c1 + c2, y_mid),
                                            egui::Align2::LEFT_CENTER,
                                            &eng.tun,
                                            font.clone(),
                                            fg,
                                        );
                                        p.text(
                                            egui::pos2(x0 + c1 + c2 + c3, y_mid),
                                            egui::Align2::LEFT_CENTER,
                                            eng.year_span(),
                                            font,
                                            fg,
                                        );

                                        if resp.clicked() {
                                            state.selected_mid = Some(eng.mid.clone());
                                        }
                                        if resp.double_clicked() {
                                            state.selected_mid = Some(eng.mid.clone());
                                            confirmed_mid = Some(eng.mid.clone());
                                        }
                                    }
                                });
                        });
                    });
            });
        });

    if let Some(mid) = confirmed_mid {
        return ModelSelectAction::ConfirmMid(mid);
    }
    if state.selected_mid != prev_mid {
        if let Some(ref mid) = state.selected_mid {
            return ModelSelectAction::HighlightMid(mid.clone());
        }
    }
    ModelSelectAction::None
}

fn framed_column(
    ui: &mut Ui,
    pal: &Palette,
    title: &str,
    width: f32,
    height: f32,
    filter: Option<&mut String>,
    add_list: impl FnOnce(&mut Ui),
) {
    let inner_w = (width - 12.0).max(80.0);
    egui::Frame::new()
        .fill(pal.panel_bg)
        .stroke(Stroke::new(1.2, pal.button_border))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(egui::Margin::same(5))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);
                ui.set_min_height(height);
                ui.set_max_height(height);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(title)
                            .strong()
                            .size(13.5)
                            .color(pal.text_primary),
                    );
                    if let Some(f) = filter {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add(
                                egui::TextEdit::singleline(f)
                                    .desired_width((inner_w * 0.48).clamp(55.0, 145.0))
                                    .hint_text(tr!("filter...")),
                            );
                        });
                    }
                });
                ui.add_space(3.0);

                let inner_h = (height - 32.0).max(40.0);
                egui::Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .stroke(Stroke::new(1.0, pal.button_border))
                    .inner_margin(egui::Margin::same(2))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_min_width(inner_w - 6.0);
                            ui.set_max_width(inner_w - 6.0);
                            ui.set_min_height(inner_h);
                            ui.set_max_height(inner_h);
                            add_list(ui);
                        });
                    });
            });
        });
}

fn list_row(
    ui: &mut Ui,
    pal: &Palette,
    left: &str,
    right: Option<&str>,
    selected: bool,
    normal_color: Color32,
    bold: bool,
) -> egui::Response {
    let w = ui.available_width().max(40.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 20.5), Sense::click());
    let bg = if selected {
        pal.selection_bg
    } else if resp.hovered() {
        pal.button_hover_bg
    } else {
        Color32::TRANSPARENT
    };
    let fg = if selected {
        pal.selection_fg
    } else {
        normal_color
    };

    let p = ui.painter();
    if bg != Color32::TRANSPARENT {
        p.rect_filled(rect, CornerRadius::same(1), bg);
    }
    let font = egui::FontId::proportional(if bold { 13.5 } else { 13.0 });
    p.text(
        egui::pos2(rect.left() + 5.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        left,
        font.clone(),
        fg,
    );
    if let Some(rtxt) = right {
        p.text(
            egui::pos2(rect.right() - 6.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            rtxt,
            egui::FontId::proportional(11.5),
            if selected { pal.selection_fg } else { pal.text_muted },
        );
    }
    resp
}

fn col_header(ui: &mut Ui, pal: &Palette, text: &str, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 20.0), Sense::hover());
    ui.painter().text(
        egui::pos2(rect.left() + 6.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::proportional(13.0),
        pal.text_primary,
    );
}
