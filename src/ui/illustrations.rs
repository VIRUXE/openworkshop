use crate::data::models::{
    HotspotBundle, IllustrationGroup, MidLinks, ParsedSpot, ServiceIllustrationItem,
};
use crate::data::Catalog;
use crate::theme::Palette;
use crate::ui::common::UiAction;
use egui::{
    Color32, ColorImage, Context, CornerRadius, FontId, Pos2, Rect, RichText, ScrollArea, Sense,
    Stroke, TextureHandle, TextureOptions, Ui, Vec2,
};
use std::collections::{HashMap, HashSet};

pub struct ImageCache {
    textures: HashMap<String, Option<(TextureHandle, [usize; 2])>>,
    order: Vec<String>,
}

impl Default for ImageCache {
    fn default() -> Self {
        Self {
            textures: HashMap::new(),
            order: Vec::new(),
        }
    }
}

impl ImageCache {
    pub fn get_or_load(
        &mut self,
        ctx: &Context,
        cat: &Catalog,
        img_id: &str,
    ) -> Option<&(TextureHandle, [usize; 2])> {
        if !self.textures.contains_key(img_id) {
            if self.order.len() > 64 {
                if let Some(oldest) = self.order.first().cloned() {
                    self.order.remove(0);
                    self.textures.remove(&oldest);
                }
            }
            let loaded = cat.idf.read_image(img_id).and_then(|bytes| {
                let img = image::load_from_memory(&bytes).ok()?;
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let ci = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                let tex = ctx.load_texture(
                    format!("ow_img_{img_id}"),
                    ci,
                    TextureOptions::LINEAR,
                );
                Some((tex, size))
            });
            self.order.push(img_id.to_string());
            self.textures.insert(img_id.to_string(), loaded);
        }
        self.textures.get(img_id).and_then(|o| o.as_ref())
    }
}

pub struct ServiceIllustrationsState {
    pub enabled_groups: HashSet<IllustrationGroup>,
}

impl Default for ServiceIllustrationsState {
    fn default() -> Self {
        Self {
            enabled_groups: IllustrationGroup::ALL.iter().copied().collect(),
        }
    }
}

/// Service illustrations filter-checkbox gallery.
pub fn show_service_illustrations(
    ui: &mut Ui,
    pal: &Palette,
    cat: &Catalog,
    items: &[ServiceIllustrationItem],
    state: &mut ServiceIllustrationsState,
    img_cache: &mut ImageCache,
    actions: &mut Vec<UiAction>,
) {
    if items.is_empty() {
        ui.label(
            RichText::new(tr!("No service illustrations linked to this vehicle."))
                .color(pal.text_muted),
        );
        return;
    }

    egui::Frame::new()
        .fill(pal.panel_bg)
        .stroke(Stroke::new(1.0, pal.button_border))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                for &grp in IllustrationGroup::ALL {
                    let count = items.iter().filter(|i| i.group == grp).count();
                    if count == 0 {
                        continue;
                    }
                    let mut checked = state.enabled_groups.contains(&grp);
                    if ui
                        .checkbox(&mut checked, RichText::new(format!("{} ({count})", grp.label())).strong())
                        .changed()
                    {
                        if checked {
                            state.enabled_groups.insert(grp);
                        } else {
                            state.enabled_groups.remove(&grp);
                        }
                    }
                }
            });
        });

    ui.add_space(6.0);

    let visible: Vec<&ServiceIllustrationItem> = items
        .iter()
        .filter(|i| state.enabled_groups.contains(&i.group))
        .collect();

    if visible.is_empty() {
        ui.label(RichText::new(tr!("Enable one or more categories above to display illustrations.")).color(pal.text_muted));
        return;
    }

    let avail_w = ui.available_width().max(420.0);
    let cols = if avail_w >= 960.0 {
        3
    } else if avail_w >= 620.0 {
        2
    } else {
        1
    };
    let card_gap = 8.0;
    let card_w = ((avail_w - card_gap * (cols as f32 - 1.0) - 16.0) / cols as f32).max(240.0);
    let card_img_h = 195.0;

    ScrollArea::vertical()
        .id_salt("service_ill_grid")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for row_chunk in visible.chunks(cols) {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = card_gap;
                    for item in row_chunk {
                        let resp = egui::Frame::new()
                            .fill(pal.card_cream)
                            .stroke(Stroke::new(1.2, pal.button_border))
                            .corner_radius(CornerRadius::same(2))
                            .inner_margin(egui::Margin::same(0))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_min_width(card_w);
                                    ui.set_max_width(card_w);

                                    egui::Frame::new()
                                        .fill(pal.banner_bg)
                                        .inner_margin(egui::Margin::symmetric(8, 4))
                                        .show(ui, |ui| {
                                            ui.set_min_width(card_w - 16.0);
                                            ui.set_max_width(card_w - 16.0);
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(&item.title)
                                                        .strong()
                                                        .size(13.0)
                                                        .color(pal.banner_fg),
                                                );
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(egui::Align::Center),
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new(format!("Fig {}", item.img_id))
                                                                .size(11.0)
                                                                .color(pal.banner_sub),
                                                        );
                                                    },
                                                );
                                            });
                                        });

                                    let (img_rect, img_resp) = ui.allocate_exact_size(
                                        Vec2::new(card_w, card_img_h),
                                        Sense::click(),
                                    );
                                    let p = ui.painter();
                                    p.rect_filled(img_rect, CornerRadius::ZERO, pal.card_cream);

                                    if let Some((tex, size)) =
                                        img_cache.get_or_load(ui.ctx(), cat, &item.img_id)
                                    {
                                        let aspect = size[0] as f32 / (size[1].max(1) as f32);
                                        let box_w = img_rect.width() - 14.0;
                                        let box_h = img_rect.height() - 14.0;
                                        let (dw, dh) = if box_w / box_h > aspect {
                                            (box_h * aspect, box_h)
                                        } else {
                                            (box_w, box_w / aspect)
                                        };
                                        let draw_rect =
                                            Rect::from_center_size(img_rect.center(), Vec2::new(dw, dh));
                                        p.image(
                                            tex.id(),
                                            draw_rect,
                                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                            Color32::WHITE,
                                        );
                                    } else {
                                        p.text(
                                            img_rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            tr_format!("Image {} unavailable", item.img_id),
                                            FontId::proportional(12.5),
                                            pal.text_muted,
                                        );
                                    }

                                    if img_resp.hovered() {
                                        p.rect_stroke(
                                            img_rect.shrink(2.0),
                                            CornerRadius::same(2),
                                            Stroke::new(2.0, pal.selection_bg),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    img_resp.on_hover_text(tr!("Click to open Zoom Graphic & Callouts"))
                                })
                                .inner
                            })
                            .inner;

                        if resp.clicked() {
                            actions.push(UiAction::OpenImage {
                                img_id: item.img_id.clone(),
                                title: format!("{} (Fig {})", item.title, item.img_id),
                                doc_hint: None,
                            });
                        }
                    }
                });
                ui.add_space(card_gap);
            }
        });
}

/// Interactive Zoom Graphic + Embedded Binary Hotspot Callouts + On-Demand Document Legend Viewer.
pub struct ZoomViewerState {
    pub open: bool,
    pub img_id: String,
    pub title: String,
    pub doc_hint: Option<String>,
    pub zoom: f32,
    pub pan: Vec2,
    pub fit_mode: bool,
    pub show_hotspots: bool,
    pub selected_label: Option<String>,
    pub legend_filter: String,
    pub show_wire_colours: bool,
    pub hotspots: Option<HotspotBundle>,
    pub hotspots_loaded_key: String,
    pub save_status: Option<String>,
}

impl Default for ZoomViewerState {
    fn default() -> Self {
        Self {
            open: false,
            img_id: String::new(),
            title: String::new(),
            doc_hint: None,
            zoom: 1.0,
            pan: Vec2::ZERO,
            fit_mode: true,
            show_hotspots: true,
            selected_label: None,
            legend_filter: String::new(),
            show_wire_colours: false,
            hotspots: None,
            hotspots_loaded_key: String::new(),
            save_status: None,
        }
    }
}

impl ZoomViewerState {
    pub fn open_image(&mut self, img_id: String, title: String, doc_hint: Option<String>) {
        self.open = true;
        self.img_id = img_id;
        self.title = title;
        self.doc_hint = doc_hint;
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
        self.fit_mode = true;
        self.selected_label = None;
        self.legend_filter.clear();
        self.save_status = None;
    }
}

pub fn show_zoom_viewer_window(
    ctx: &Context,
    pal: &Palette,
    cat: &Catalog,
    vehicle_links: Option<&MidLinks>,
    state: &mut ZoomViewerState,
    img_cache: &mut ImageCache,
) {
    if !state.open {
        return;
    }

    let load_key = format!(
        "{}|{}",
        state.img_id,
        state.doc_hint.as_deref().unwrap_or("")
    );
    if state.hotspots_loaded_key != load_key {
        state.hotspots =
            cat.load_hotspots_for(&state.img_id, state.doc_hint.as_deref(), vehicle_links);
        state.hotspots_loaded_key = load_key;
    }

    let screen = ctx.content_rect();
    let win_size = Vec2::new(
        (screen.width() - 48.0).max(680.0),
        (screen.height() - 60.0).max(480.0),
    );
    let mut keep_open = state.open;

    egui::Window::new(tr_format!("Zoom graphic - {}", state.title))
        .id(egui::Id::unique("openworkshop_zoom_graphic_win"))
        .open(&mut keep_open)
        .default_size(win_size)
        .resizable(true)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("ID: {}", state.img_id))
                        .strong()
                        .monospace()
                        .color(pal.accent_blue),
                );
                if let Some(ref hs) = state.hotspots {
                    ui.label(
                        RichText::new(format!("({})", hs.source_file))
                            .size(11.5)
                            .color(pal.text_muted),
                    );
                }
                ui.separator();
                if ui.button(tr!("Fit")).clicked() {
                    state.fit_mode = true;
                    state.pan = Vec2::ZERO;
                }
                if ui.button("100%").clicked() {
                    state.fit_mode = false;
                    state.zoom = 1.0;
                    state.pan = Vec2::ZERO;
                }
                if ui.button("150%").clicked() {
                    state.fit_mode = false;
                    state.zoom = 1.5;
                }
                if ui.button("200%").clicked() {
                    state.fit_mode = false;
                    state.zoom = 2.0;
                }
                if ui.button("−").clicked() {
                    state.fit_mode = false;
                    state.zoom = (state.zoom / 1.25).clamp(0.25, 8.0);
                }
                ui.label(format!("{:.0}%", state.zoom * 100.0));
                if ui.button("+").clicked() {
                    state.fit_mode = false;
                    state.zoom = (state.zoom * 1.25).clamp(0.25, 8.0);
                }
                ui.separator();
                if state.hotspots.is_some() {
                    ui.checkbox(&mut state.show_hotspots, tr!("Show callout boxes"));
                    ui.checkbox(&mut state.show_wire_colours, tr!("Wire colours"));
                }
                ui.separator();
                if ui.button(tr!("Save PNG...")).clicked() {
                    if let Some(raw) = cat.idf.read_image(&state.img_id) {
                        if let Ok(img) = image::load_from_memory(&raw) {
                            if let Some(dest) = rfd::FileDialog::new()
                                .set_file_name(format!("openworkshop_{}.png", state.img_id))
                                .add_filter(tr!("PNG image"), &["png"])
                                .save_file()
                            {
                                match img.save(&dest) {
                                    Ok(_) => {
                                        state.save_status =
                                            Some(tr_format!("Saved to {}", dest.display()));
                                    }
                                    Err(e) => {
                                        state.save_status = Some(tr_format!("Save failed: {e}", e = e));
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(ref st) = state.save_status {
                    ui.label(RichText::new(st).size(11.5).color(pal.ok_green));
                }
            });
            ui.separator();

            let has_legend = state
                .hotspots
                .as_ref()
                .is_some_and(|hs| !hs.legends.is_empty() || !hs.spots.is_empty())
                || state.show_wire_colours;
            let legend_w = if has_legend { 290.0 } else { 0.0 };
            let canvas_w =
                (ui.available_width() - legend_w - if has_legend { 10.0 } else { 0.0 }).max(320.0);
            let canvas_h = ui.available_height().max(320.0);

            let (variant_dims, spots): (Option<(f32, f32)>, Vec<ParsedSpot>) = state
                .hotspots
                .as_ref()
                .map(|hs| {
                    let dims = if hs.width > 0.0 && hs.height > 0.0 {
                        Some((hs.width, hs.height))
                    } else {
                        None
                    };
                    (dims, hs.spots.clone())
                })
                .unwrap_or((None, Vec::new()));

            ui.horizontal_top(|ui| {
                let (canvas_rect, resp) =
                    ui.allocate_exact_size(Vec2::new(canvas_w, canvas_h), Sense::click_and_drag());
                let p = ui.painter_at(canvas_rect);
                p.rect_filled(canvas_rect, CornerRadius::same(2), pal.card_cream);
                p.rect_stroke(
                    canvas_rect,
                    CornerRadius::same(2),
                    Stroke::new(1.0, pal.button_border),
                    egui::StrokeKind::Inside,
                );

                if resp.dragged() {
                    state.fit_mode = false;
                    state.pan += resp.drag_delta();
                }

                if resp.hovered() {
                    let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
                    if scroll_y.abs() > 0.1 {
                        state.fit_mode = false;
                        let factor = (1.0 + scroll_y * 0.002).clamp(0.75, 1.35);
                        state.zoom = (state.zoom * factor).clamp(0.2, 8.0);
                    }
                }

                if let Some((tex, size)) = img_cache.get_or_load(ctx, cat, &state.img_id) {
                    let iw = size[0] as f32;
                    let ih = size[1] as f32;
                    if state.fit_mode {
                        let pad = 20.0;
                        let sx = (canvas_rect.width() - pad) / iw.max(1.0);
                        let sy = (canvas_rect.height() - pad) / ih.max(1.0);
                        state.zoom = sx.min(sy).clamp(0.2, 4.0);
                    }
                    let draw_size = Vec2::new(iw * state.zoom, ih * state.zoom);
                    let img_rect =
                        Rect::from_center_size(canvas_rect.center() + state.pan, draw_size);

                    p.image(
                        tex.id(),
                        img_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );

                    if state.show_hotspots && !spots.is_empty() {
                        let (vw, vh) = variant_dims.unwrap_or((iw, ih));
                        let hover_pos = resp.hover_pos();
                        let mut hovered_spot: Option<ParsedSpot> = None;

                        for sp in &spots {
                            let sx = img_rect.width() / vw;
                            let sy = img_rect.height() / vh;
                            let r = Rect::from_min_max(
                                Pos2::new(
                                    img_rect.left() + sp.left * sx,
                                    img_rect.top() + sp.top * sy,
                                ),
                                Pos2::new(
                                    img_rect.left() + sp.right * sx,
                                    img_rect.top() + sp.bottom * sy,
                                ),
                            );
                            let is_selected =
                                state.selected_label.as_deref() == Some(sp.label.as_str());
                            let is_hovered = hover_pos.is_some_and(|hp| r.contains(hp));
                            if is_hovered {
                                hovered_spot = Some(sp.clone());
                                if resp.clicked() {
                                    state.selected_label = Some(sp.label.clone());
                                }
                            }
                            let (fill, stroke) = if is_selected {
                                (
                                    Color32::from_rgba_unmultiplied(235, 42, 36, 65),
                                    Stroke::new(2.4, Color32::from_rgb(220, 20, 20)),
                                )
                            } else if is_hovered {
                                (
                                    Color32::from_rgba_unmultiplied(255, 204, 0, 85),
                                    Stroke::new(2.0, Color32::from_rgb(185, 110, 0)),
                                )
                            } else {
                                (
                                    Color32::from_rgba_unmultiplied(24, 118, 224, 28),
                                    Stroke::new(
                                        1.1,
                                        Color32::from_rgba_unmultiplied(18, 92, 198, 175),
                                    ),
                                )
                            };
                            p.rect_filled(r, CornerRadius::same(2), fill);
                            p.rect_stroke(r, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
                        }

                        if let Some(sp) = hovered_spot {
                            let mut lines = vec![tr_format!("Callout {} (type {})", sp.label, sp.spot_type)];
                            if let Some(ref hs) = state.hotspots {
                                let norm_lbl = sp
                                    .label
                                    .split_whitespace()
                                    .collect::<Vec<_>>()
                                    .join(" ")
                                    .to_lowercase();
                                if let Some(col_name) = hs.wd_colours.get(&norm_lbl) {
                                    lines.push(tr_format!("Wire colour: {col_name}", col_name = col_name));
                                }
                                for leg in &hs.legends {
                                    if let Some(descs) = leg.labels.get(&sp.label) {
                                        for d in descs {
                                            lines.push(format!("[{}] {}", leg.doc, d));
                                        }
                                    }
                                }
                            }
                            resp.on_hover_text(lines.join("\n"));
                        }
                    }
                } else {
                    p.text(
                        canvas_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        tr_format!("Illustration {} was not found in the .IDF graphics containers.", state.img_id),
                        FontId::proportional(14.0),
                        pal.text_muted,
                    );
                }

                if has_legend {
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(pal.panel_bg)
                        .stroke(Stroke::new(1.0, pal.button_border))
                        .corner_radius(CornerRadius::same(3))
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_min_width(legend_w - 16.0);
                                ui.set_max_width(legend_w - 16.0);
                                ui.set_min_height(canvas_h - 16.0);
                                ui.set_max_height(canvas_h - 16.0);

                                ui.label(
                                    RichText::new(tr!("Callout Legend (Document-Scoped)"))
                                        .strong()
                                        .size(13.0)
                                        .color(pal.accent_blue),
                                );
                                ui.add(
                                    egui::TextEdit::singleline(&mut state.legend_filter)
                                        .desired_width(f32::INFINITY)
                                        .hint_text(tr!("Filter callouts or wire codes...")),
                                );
                                if state.selected_label.is_some()
                                    && ui.small_button(tr!("Clear selection")).clicked()
                                {
                                    state.selected_label = None;
                                }
                                ui.separator();

                                let q = state.legend_filter.trim().to_lowercase();
                                ScrollArea::vertical()
                                    .id_salt("zoom_legend_scroll")
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        if let Some(ref hs) = state.hotspots {
                                            if state.show_wire_colours {
                                                ui.label(
                                                    RichText::new(tr!("Wiring Colour Codes"))
                                                        .strong()
                                                        .color(pal.accent_blue),
                                                );
                                                let mut cols: Vec<(&String, &String)> =
                                                    hs.wd_colours.iter().collect();
                                                cols.sort_by_key(|(k, _)| *k);
                                                for (k, v) in cols {
                                                    if !q.is_empty()
                                                        && !k.to_lowercase().contains(&q)
                                                        && !v.to_lowercase().contains(&q)
                                                    {
                                                        continue;
                                                    }
                                                    ui.horizontal(|ui| {
                                                        ui.label(RichText::new(k).monospace().strong());
                                                        ui.label(format!("= {v}"));
                                                    });
                                                }
                                                ui.separator();
                                            }

                                            if hs.legends.is_empty() && !spots.is_empty() {
                                                ui.label(
                                                    RichText::new(tr_format!(
                                                        "{} interactive hotspot region(s) detected on diagram.",
                                                        spots.len()
                                                    ))
                                                    .size(12.0)
                                                    .color(pal.text_muted),
                                                );
                                                let mut uniq: Vec<String> = spots
                                                    .iter()
                                                    .map(|s| s.label.clone())
                                                    .collect();
                                                uniq.sort();
                                                uniq.dedup();
                                                ui.horizontal_wrapped(|ui| {
                                                    for lbl in uniq {
                                                        let sel = state.selected_label.as_deref()
                                                            == Some(lbl.as_str());
                                                        if ui.selectable_label(sel, &lbl).clicked() {
                                                            state.selected_label = Some(lbl);
                                                        }
                                                    }
                                                });
                                            }

                                            for leg in &hs.legends {
                                                let hdr = if leg.heading.is_empty() {
                                                    leg.doc.clone()
                                                } else {
                                                    format!("{} - {}", leg.doc, leg.heading)
                                                };
                                                ui.label(
                                                    RichText::new(hdr)
                                                        .strong()
                                                        .size(12.0)
                                                        .color(pal.accent_blue),
                                                );
                                                let mut pairs: Vec<(&String, &Vec<String>)> =
                                                    leg.labels.iter().collect();
                                                pairs.sort_by(|a, b| {
                                                    a.0.parse::<u32>()
                                                        .unwrap_or(999_999)
                                                        .cmp(&b.0.parse::<u32>().unwrap_or(999_999))
                                                        .then(a.0.cmp(b.0))
                                                });
                                                for (lbl, descs) in pairs {
                                                    let joined = descs.join("; ");
                                                    if !q.is_empty()
                                                        && !lbl.to_lowercase().contains(&q)
                                                        && !joined.to_lowercase().contains(&q)
                                                    {
                                                        continue;
                                                    }
                                                    let sel = state.selected_label.as_deref()
                                                        == Some(lbl.as_str());
                                                    let row_resp = ui.selectable_label(
                                                        sel,
                                                        RichText::new(format!("{lbl}: {joined}"))
                                                            .size(12.0),
                                                    );
                                                    if row_resp.clicked() {
                                                        state.selected_label = Some(lbl.clone());
                                                    }
                                                }
                                                ui.add_space(6.0);
                                            }
                                        }
                                    });
                            });
                        });
                }
            });
        });

    state.open = keep_open;
}
