use crate::config::{find_idf_root, is_valid_autodata_dir, AppConfig, AppTheme};
use crate::data::models::{DtcDetail, DtcSummary, VehicleClass};
use crate::data::{Catalog, DTC_FAMILIES};
use crate::theme::Palette;
use crate::ui::common::{badge_pill, UiAction};
use egui::{Color32, CornerRadius, RichText, ScrollArea, Stroke, Ui};
use std::path::PathBuf;

pub struct DtcBrowserState {
    pub query: String,
    pub family: String,
    pub last_query: String,
    pub last_family: String,
    pub total: usize,
    pub results: Vec<DtcSummary>,
    pub selected_code: Option<String>,
    pub detail: Option<DtcDetail>,
}

impl Default for DtcBrowserState {
    fn default() -> Self {
        Self {
            query: String::new(),
            family: String::new(),
            last_query: "__INIT__".to_string(),
            last_family: String::new(),
            total: 0,
            results: Vec::new(),
            selected_code: None,
            detail: None,
        }
    }
}

pub fn show_global_dtc_screen(
    ui: &mut Ui,
    pal: &Palette,
    cat: &Catalog,
    state: &mut DtcBrowserState,
    actions: &mut Vec<UiAction>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(tr!("Global Diagnostic Trouble Codes (OBD-II / Manufacturer)"))
                .strong()
                .size(15.5)
                .color(pal.accent_blue),
        );
        ui.separator();
        ui.label(tr!("Search:"));
        ui.add(
            egui::TextEdit::singleline(&mut state.query)
                .desired_width(240.0)
                .hint_text(tr!("e.g. P0420, misfire, oxygen sensor...")),
        );
        if !state.query.is_empty() && ui.button(tr!("Clear")).clicked() {
            state.query.clear();
        }
    });
    ui.add_space(4.0);

    ui.horizontal_wrapped(|ui| {
        if ui
            .selectable_label(state.family.is_empty(), tr_format!("All ({})", cat.stats.dtc))
            .clicked()
        {
            state.family.clear();
        }
        for &fam in DTC_FAMILIES {
            let cnt = cat.dtc_family_counts.get(fam).copied().unwrap_or(0);
            let sel = state.family == fam;
            if ui
                .selectable_label(sel, RichText::new(format!("{fam} ({cnt})")).size(11.5))
                .clicked()
            {
                state.family = if sel { String::new() } else { fam.to_string() };
            }
        }
    });
    ui.separator();

    if state.query != state.last_query || state.family != state.last_family {
        let (total, results) = cat.search_dtc(&state.query, &state.family, 200);
        state.total = total;
        state.results = results;
        state.last_query = state.query.clone();
        state.last_family = state.family.clone();
        if let Some(first) = state.results.first() {
            if state
                .selected_code
                .as_ref()
                .is_none_or(|c| !state.results.iter().any(|r| &r.code == c))
            {
                state.selected_code = Some(first.code.clone());
                state.detail = cat.dtc_detail(&first.code);
            }
        }
    }

    let avail_w = ui.available_width().max(540.0);
    let left_w = (avail_w * 0.44).clamp(280.0, 440.0);
    let avail_h = ui.available_height().max(260.0);

    ui.horizontal_top(|ui| {
        egui::Frame::new()
            .fill(pal.panel_bg)
            .stroke(Stroke::new(1.0, pal.button_border))
            .corner_radius(CornerRadius::same(3))
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(left_w - 12.0);
                    ui.set_max_width(left_w - 12.0);
                    ui.set_min_height(avail_h - 10.0);
                    ui.set_max_height(avail_h - 10.0);

                    ui.label(
                        RichText::new(tr_format!(
                            "Showing {} of {} matching codes",
                            state.results.len(),
                            state.total
                        ))
                        .size(12.0)
                        .color(pal.text_muted),
                    );
                    ui.add_space(3.0);

                    ScrollArea::vertical()
                        .id_salt("dtc_list_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for (i, item) in state.results.iter().enumerate() {
                                let sel =
                                    state.selected_code.as_deref() == Some(item.code.as_str());
                                let bg = if sel {
                                    pal.selection_bg
                                } else if i % 2 == 0 {
                                    pal.zebra_cyan
                                } else {
                                    pal.zebra_cream
                                };
                                let fg = if sel {
                                    pal.selection_fg
                                } else {
                                    pal.text_primary
                                };
                                let resp = egui::Frame::new()
                                    .fill(bg)
                                    .inner_margin(egui::Margin::symmetric(6, 4))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(&item.code)
                                                    .monospace()
                                                    .strong()
                                                    .size(13.0)
                                                    .color(fg),
                                            );
                                            ui.label(
                                                RichText::new(&item.title).size(12.5).color(fg),
                                            );
                                        });
                                    })
                                    .response
                                    .interact(egui::Sense::click());
                                if resp.clicked() {
                                    state.selected_code = Some(item.code.clone());
                                    state.detail = cat.dtc_detail(&item.code);
                                }
                            }
                        });
                });
            });

        ui.add_space(6.0);

        let right_w = (ui.available_width() - 4.0).max(260.0);
        egui::Frame::new()
            .fill(pal.panel_bg)
            .stroke(Stroke::new(1.0, pal.button_border))
            .corner_radius(CornerRadius::same(3))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(right_w - 20.0);
                    ui.set_max_width(right_w - 20.0);
                    ui.set_min_height(avail_h - 10.0);
                    ui.set_max_height(avail_h - 10.0);

                    if let Some(ref detail) = state.detail {
                        render_dtc_detail(ui, pal, detail, actions);
                    } else {
                        ui.label(
                            RichText::new(
                                tr!("Select a DTC code to inspect details and vehicle document mentions."),
                            )
                            .color(pal.text_muted),
                        );
                    }
                });
            });
    });
}

pub fn render_dtc_detail(
    ui: &mut Ui,
    pal: &Palette,
    detail: &DtcDetail,
    actions: &mut Vec<UiAction>,
) {
    ui.horizontal_wrapped(|ui| {
        badge_pill(ui, &detail.code, pal.banner_bg, pal.banner_fg);
        if !detail.namespace.is_empty() {
            badge_pill(ui, &detail.namespace, pal.accordion_open_bg, pal.accent_blue);
        }
    });
    ui.add_space(4.0);
    ui.label(RichText::new(&detail.title).strong().size(15.5));
    if !detail.cause.is_empty() {
        ui.add_space(3.0);
        ui.label(
            RichText::new(tr_format!("Probable cause: {}", detail.cause))
                .size(12.5)
                .color(pal.text_muted),
        );
    }
    ui.separator();

    ui.label(
        RichText::new(tr_format!(
            "Diagnostic Document Cross-References ({} document(s))",
            detail.mentions.len()
        ))
        .strong()
        .size(13.5)
        .color(pal.accent_blue),
    );
    ui.add_space(4.0);

    ScrollArea::vertical()
        .id_salt(("dtc_mentions_scroll", &detail.code))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if detail.mentions.is_empty() {
                ui.label(
                    RichText::new(
                        tr!("No vehicle-specific diagnostic document mentions found for this code."),
                    )
                    .color(pal.text_muted),
                );
            }
            for (i, m) in detail.mentions.iter().enumerate() {
                let bg = if i % 2 == 0 {
                    pal.zebra_cyan
                } else {
                    pal.zebra_cream
                };
                egui::Frame::new()
                    .fill(bg)
                    .inner_margin(egui::Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&m.doc).monospace().strong());
                            if !m.system.is_empty() {
                                ui.label(RichText::new(&m.system).color(pal.text_muted));
                            }
                            if !m.manufacturers.is_empty() {
                                badge_pill(
                                    ui,
                                    &m.manufacturers.join(", "),
                                    pal.accordion_open_bg,
                                    pal.text_primary,
                                );
                            }
                            if m.inferred_man {
                                badge_pill(ui, "prefix", pal.warn_bg, pal.warn_fg);
                            }
                            if let Some(ref mid) = m.sample_mid {
                                if ui
                                    .small_button(tr_format!("Open {mid} ({} vehicles)", m.mid_count, mid = mid))
                                    .clicked()
                                {
                                    actions.push(UiAction::JumpToMid(mid.clone()));
                                }
                            }
                        });
                    });
            }
        });
}

/// F5 / Ctrl+K Quick Search Modal across all 21,570 vehicles (make, model, engine code, MID).
pub fn show_quick_search_modal(
    ctx: &egui::Context,
    pal: &Palette,
    cat: &Catalog,
    open: &mut bool,
    query: &mut String,
    actions: &mut Vec<UiAction>,
) {
    if !*open {
        return;
    }
    let mut keep_open = *open;
    let mut picked = false;
    egui::Window::new(tr!("F5 - Engine Code & Vehicle Quick Search"))
        .id(egui::Id::unique("openworkshop_quick_search_modal"))
        .open(&mut keep_open)
        .default_size(egui::vec2(680.0, 440.0))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr!("Find:")).strong());
                let resp = ui.add(
                    egui::TextEdit::singleline(query)
                        .desired_width(f32::INFINITY)
                        .hint_text(tr!("Type engine code (e.g. Z19DTH, 199B1.000), model (Golf 1.9 TDI), or MID (ALF00051)...")),
                );
                resp.request_focus();
            });
            ui.separator();
            let hits = cat.search_engines(query, None, 60);
            if query.trim().is_empty() {
                ui.label(
                    RichText::new(tr!("Enter an engine code, make/model, displacement, or MID to jump directly to a vehicle."))
                        .color(pal.text_muted),
                );
            } else if hits.is_empty() {
                ui.label(RichText::new(tr!("No vehicles match that query.")).color(pal.text_muted));
            } else {
                ScrollArea::vertical().show(ui, |ui| {
                    for (i, eng) in hits.iter().enumerate() {
                        let bg = if i % 2 == 0 {
                            pal.zebra_cyan
                        } else {
                            pal.zebra_cream
                        };
                        let resp = egui::Frame::new()
                            .fill(bg)
                            .inner_margin(egui::Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(format!("{} {} {}", eng.man, eng.model, eng.short_engine_name()))
                                            .strong(),
                                    );
                                    if !eng.ecode.is_empty() {
                                        badge_pill(ui, &eng.ecode, pal.banner_bg, pal.banner_fg);
                                    }
                                    let yrs = eng.year_span();
                                    if !yrs.is_empty() {
                                        ui.label(RichText::new(yrs).color(pal.year_blue));
                                    }
                                    if !eng.power.is_empty() {
                                        ui.label(RichText::new(&eng.power).color(pal.text_muted));
                                    }
                                    ui.label(
                                        RichText::new(&eng.mid)
                                            .monospace()
                                            .size(11.0)
                                            .color(pal.text_muted),
                                    );
                                });
                            })
                            .response
                            .interact(egui::Sense::click());
                        if resp.clicked() {
                            actions.push(UiAction::JumpToMid(eng.mid.clone()));
                            picked = true;
                        }
                    }
                });
            }
        });
    *open = keep_open && !picked;
}

/// F6 - Last 20x Recently Viewed Vehicles modal.
pub fn show_recent_vehicles_modal(
    ctx: &egui::Context,
    pal: &Palette,
    cat: &Catalog,
    open: &mut bool,
    recent_mids: &[String],
    actions: &mut Vec<UiAction>,
) {
    if !*open {
        return;
    }
    let mut keep_open = *open;
    let mut picked = false;
    egui::Window::new(tr!("F6 - Last 20 Vehicles (20x)"))
        .id(egui::Id::unique("openworkshop_recent_modal"))
        .open(&mut keep_open)
        .default_size(egui::vec2(580.0, 380.0))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .collapsible(false)
        .show(ctx, |ui| {
            if recent_mids.is_empty() {
                ui.label(
                    RichText::new(tr!("No vehicles opened yet. Select any vehicle from Model Selection to populate your 20x history."))
                        .color(pal.text_muted),
                );
            } else {
                ScrollArea::vertical().show(ui, |ui| {
                    for (i, mid) in recent_mids.iter().enumerate() {
                        if let Some(eng) = cat.engine(mid) {
                            let bg = if i % 2 == 0 {
                                pal.zebra_cyan
                            } else {
                                pal.zebra_cream
                            };
                            let resp = egui::Frame::new()
                                .fill(bg)
                                .inner_margin(egui::Margin::symmetric(8, 5))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(RichText::new(format!("{}.", i + 1)).color(pal.text_muted));
                                        ui.label(RichText::new(eng.banner_title()).strong());
                                        if !eng.ecode.is_empty() {
                                            badge_pill(ui, &eng.ecode, pal.banner_bg, pal.banner_fg);
                                        }
                                    });
                                })
                                .response
                                .interact(egui::Sense::click());
                            if resp.clicked() {
                                actions.push(UiAction::JumpToMid(eng.mid.clone()));
                                picked = true;
                            }
                        }
                    }
                });
            }
        });
    *open = keep_open && !picked;
}

#[derive(Debug, Clone)]
pub enum SetupAction {
    Apply {
        dir: PathBuf,
        archive_key: Option<String>,
    },
    ResetAutoDetect,
}

/// F3 - Setup Modal (AutoData Directory, optional Archive Key, Theme, UI Scale, Fullscreen, Workshop Hourly Rate).
#[allow(clippy::too_many_arguments)]
pub fn show_setup_modal(
    ctx: &egui::Context,
    open: &mut bool,
    cfg: &mut AppConfig,
    current_dir: &PathBuf,
    current_verinfo: Option<&(String, String)>,
    dir_edit_buf: &mut String,
    key_edit_buf: &mut String,
    is_loading: bool,
    load_status: &str,
    load_error: Option<&str>,
    has_loaded_catalog: bool,
) -> Option<SetupAction> {
    if !*open {
        return None;
    }
    let mut action = None;
    let mut keep_open = *open;
    let mut close_clicked = false;

    if dir_edit_buf.is_empty() {
        *dir_edit_buf = current_dir.display().to_string();
    }

    egui::Window::new(tr!("F3 - Set-up & Preferences"))
        .id(egui::Id::unique("openworkshop_setup_modal"))
        .open(&mut keep_open)
        .default_size(egui::vec2(600.0, 440.0))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .collapsible(false)
        .show(ctx, |ui| {
            use crate::pt_pt::Language;
            ui.horizontal(|ui| {
                ui.label(tr!("Language"));
                let previous = cfg.language;
                ui.selectable_value(&mut cfg.language, None, tr!("System default"));
                ui.selectable_value(&mut cfg.language, Some(Language::English), "English");
                ui.selectable_value(&mut cfg.language, Some(Language::Portuguese), "Português (Portugal)");
                if previous != cfg.language {
                    cfg.save();
                }
            });
            if cfg.language.unwrap_or_else(crate::pt_pt::system_language) != crate::pt_pt::current() {
                ui.label(tr!("Restart OpenWorkshop to apply the language change."));
            }
            ui.separator();
            ui.heading(tr!("AutoData Directory"));
            ui.label(
                RichText::new(
                    tr!("Folder containing COMMON/, ENG/, and GRAPHICS/ .IDF files (for example ADCDA2)."),
                )
                .size(12.0),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_enabled(
                    !is_loading,
                    egui::TextEdit::singleline(dir_edit_buf)
                        .desired_width(420.0)
                        .hint_text(r"e.g. C:\ADCDA2"),
                );
                if ui
                    .add_enabled(!is_loading, egui::Button::new(tr!("Apply")))
                    .clicked()
                {
                    let entered = PathBuf::from(dir_edit_buf.trim());
                    let resolved = find_idf_root(&entered).unwrap_or(entered);
                    *dir_edit_buf = resolved.display().to_string();
                    let key_opt = {
                        let k = key_edit_buf.trim();
                        if k.is_empty() {
                            None
                        } else {
                            Some(k.to_string())
                        }
                    };
                    action = Some(SetupAction::Apply {
                        dir: resolved,
                        archive_key: key_opt,
                    });
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr!("Archive Key (optional):")).size(12.0));
                ui.add_enabled(
                    !is_loading,
                    egui::TextEdit::singleline(key_edit_buf)
                        .desired_width(305.0)
                        .hint_text(tr!("Leave blank for 3.45 (CDA3.44), or enter key / 40-hex SHA-1")),
                );
            });
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!is_loading, egui::Button::new(tr!("Browse Folder...")))
                    .clicked()
                {
                    if let Some(folder) = rfd::FileDialog::new()
                        .set_title(tr!("Select AutoData Directory (containing COMMON/, ENG/, GRAPHICS/ .IDF files)"))
                        .pick_folder()
                    {
                        let resolved = find_idf_root(&folder).unwrap_or(folder);
                        *dir_edit_buf = resolved.display().to_string();
                        let key_opt = {
                            let k = key_edit_buf.trim();
                            if k.is_empty() {
                                None
                            } else {
                                Some(k.to_string())
                            }
                        };
                        action = Some(SetupAction::Apply {
                            dir: resolved,
                            archive_key: key_opt,
                        });
                    }
                }
                if ui
                    .add_enabled(!is_loading, egui::Button::new(tr!("Reset to Auto-Detect")))
                    .clicked()
                {
                    action = Some(SetupAction::ResetAutoDetect);
                }
                if has_loaded_catalog && load_error.is_none() && !is_loading {
                    let ver_suffix = current_verinfo
                        .map(|(p, v)| format!(" ({p} / {v})"))
                        .unwrap_or_default();
                    ui.label(
                        RichText::new(tr_format!("Loaded cleanly{ver_suffix}", ver_suffix = ver_suffix))
                            .size(12.0)
                            .color(Color32::from_rgb(26, 148, 56)),
                    );
                } else if !is_loading && !is_valid_autodata_dir(&PathBuf::from(dir_edit_buf.trim())) {
                    ui.label(
                        RichText::new(tr!("COMMON/MIDS.IDF not found at entered path"))
                            .size(12.0)
                            .color(Color32::from_rgb(202, 32, 28)),
                    );
                }
            });

            if is_loading {
                ui.add_space(6.0);
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(35, 128, 232, 24))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(35, 128, 232)))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(RichText::new(load_status).size(12.0));
                        });
                    });
            } else if let Some(err) = load_error {
                ui.add_space(6.0);
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(202, 32, 28, 24))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(202, 32, 28)))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(tr!("Could not open selected AutoData Directory"))
                                .strong()
                                .size(12.5)
                                .color(Color32::from_rgb(202, 32, 28)),
                        );
                        ui.label(RichText::new(err).size(11.5));
                        if has_loaded_catalog {
                            ui.label(
                                RichText::new(tr_format!(
                                    "Your previous working archive ({}) is still active.",
                                    current_dir.display()
                                ))
                                .size(11.5)
                                .italics(),
                            );
                        }
                    });
            }

            if let Some(cfg_path) = AppConfig::config_path() {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(tr_format!("Config file: {}", cfg_path.display()))
                        .size(11.0)
                        .monospace(),
                );
            }

            ui.separator();
            ui.heading(tr!("Appearance"));
            ui.horizontal(|ui| {
                ui.label(tr!("Theme:"));
                if ui
                    .selectable_value(&mut cfg.theme, AppTheme::ClassicWorkshop, tr!("Classic Light"))
                    .changed()
                {
                    cfg.save();
                }
                if ui
                    .selectable_value(&mut cfg.theme, AppTheme::WorkshopDark, tr!("Workshop Dark"))
                    .changed()
                {
                    cfg.save();
                }
            });
            ui.horizontal(|ui| {
                ui.label(tr!("UI Scale:"));
                if ui
                    .add(egui::Slider::new(&mut cfg.ui_scale, 0.80..=1.60).step_by(0.05))
                    .changed()
                {
                    cfg.save();
                }
                if ui.small_button(tr!("Normal (1.0)")).clicked() {
                    cfg.ui_scale = 1.0;
                    cfg.save();
                }
            });
            ui.horizontal(|ui| {
                if ui
                    .checkbox(
                        &mut cfg.borderless_fullscreen,
                        tr!("Borderless Fullscreen (F11 toggles anytime; starts maximized otherwise)"),
                    )
                    .changed()
                {
                    cfg.save();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(
                        cfg.borderless_fullscreen,
                    ));
                }
            });

            ui.separator();
            ui.heading(tr!("Workshop Labour Rate (Repair Times Estimator)"));
            ui.horizontal(|ui| {
                ui.label(tr!("Currency:"));
                if ui
                    .add(egui::TextEdit::singleline(&mut cfg.currency_symbol).desired_width(40.0))
                    .changed()
                {
                    cfg.save();
                }
                ui.label(tr!("Hourly Rate:"));
                if ui
                    .add(egui::DragValue::new(&mut cfg.hourly_rate).range(0.0..=500.0))
                    .changed()
                {
                    cfg.save();
                }
            });
            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(tr!("Close")).clicked() {
                    close_clicked = true;
                }
            });
        });

    *open = keep_open && !close_clicked;
    action
}

/// F9 - Catalog Coverage & Keyboard Shortcuts Info Modal.
pub fn show_info_modal(ctx: &egui::Context, pal: &Palette, cat: &Catalog, open: &mut bool) {
    if !*open {
        return;
    }
    let mut keep_open = *open;
    egui::Window::new(tr!("F9 - OpenWorkshop Catalog Information"))
        .id(egui::Id::unique("openworkshop_info_modal"))
        .open(&mut keep_open)
        .default_size(egui::vec2(540.0, 420.0))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(tr!("OpenWorkshop (Native Cross-Platform Rust)"))
                    .strong()
                    .size(16.0)
                    .color(pal.accent_blue),
            );
            ui.label(
                RichText::new(tr!("Offline-first workshop technical reference reading directly from .IDF archive containers on demand."))
                    .color(pal.text_muted),
            );
            ui.label(
                RichText::new(tr_format!("AutoData Directory: {}", cat.autodata_dir.display()))
                    .monospace()
                    .size(11.5)
                    .color(pal.text_muted),
            );
            if let Some((ref prod, ref ver)) = cat.verinfo {
                ui.label(
                    RichText::new(tr_format!("Archive Release: {prod} (VersionNo {ver})", prod = prod, ver = ver))
                        .size(11.5)
                        .color(pal.text_muted),
                );
            }
            ui.separator();
            let s = &cat.stats;
            egui::Grid::new("info_stats_grid").striped(true).show(ui, |ui| {
                stat_row(ui, pal, tr!("Manufacturers / Models / Engines"), &format!("{} / {} / {}", s.manufacturers, s.models, s.engines));
                stat_row(ui, pal, tr!("Diagnostic Trouble Codes (DTC)"), &format!("{}", s.dtc));
                stat_row(ui, pal, tr!("Technical Data / Alignment / RT Sheets"), &format!("{} / {} / {}", s.td_sheets, s.wa_sheets, s.rt_sheets));
                stat_row(ui, pal, tr!("Known Fixes & Bulletins (TSB.IDF)"), &format!("{}", s.tsb_bulletins));
                stat_row(ui, pal, tr!("Timing Procedures (TB.IDF)"), &format!("{}", s.timing_procedures));
                stat_row(ui, pal, tr!("Service Schedules (SGOPS / SGNOTES)"), &format!("{} / {}", s.sgops_indexed, s.sgnotes_loaded));
                stat_row(ui, pal, tr!("Technical Note Banks (TDNOTES.IDF)"), &tr_format!("{} chunks", s.tdnotes_chunks));
                stat_row(ui, pal, tr!("Graphics Indexed (24 .IDF Containers)"), &tr_format!("{} diagrams", s.graphics_indexed));
                stat_row(ui, pal, tr!("Vehicle Link Maps (MIDLINKS.IDF)"), &tr_format!("{} vehicles", s.midlinks_indexed));
            });
            ui.separator();
            ui.label(RichText::new(tr!("Keyboard Shortcuts")).strong().color(pal.accent_blue));
            ui.label(tr!("• F1          - Context-Sensitive Help & Safety Warnings"));
            ui.label(tr!("• F2          - Global DTC Code Browser"));
            ui.label(tr!("• F3          - Set-up (AutoData Directory, Theme, Scale, Labour Rate)"));
            ui.label(tr!("• F4          - Return to Model Selection"));
            ui.label(tr!("• F5 / Ctrl+K - Quick Search (Engine Code / Model / MID)"));
            ui.label(tr!("• F6          - Last 20x Recently Viewed Vehicles"));
            ui.label(tr!("• F8          - Vehicle Type Filter (Cars / Vans / Trucks / Tractors / EV-Hybrid)"));
            ui.label(tr!("• F9          - Catalog Information"));
            ui.label(tr!("• F11         - Toggle Borderless Fullscreen"));
            ui.label(tr!("• Ctrl+F10    - Electrical & Wiring Reference (DIN 72552, Abbreviations, Wire Colours)"));
            ui.label(tr!("• Ctrl+F11    - Warning Symbols & Global Reference Banks (WLS/WANOTES/DIAPRESS)"));
            ui.label(tr!("• Enter / Esc - Confirm vehicle / close popup or navigate back"));
        });
    *open = keep_open;
}

/// F8 - Vehicle Type Selection modal (Cars, Light Commercial Vans, Trucks/HGV, Agricultural, Hybrid/EV/Gas).
pub fn show_vehicle_type_modal(
    ctx: &egui::Context,
    pal: &Palette,
    cat: &Catalog,
    open: &mut bool,
    current: VehicleClass,
) -> Option<VehicleClass> {
    if !*open {
        return None;
    }
    let mut keep_open = *open;
    let mut chosen: Option<VehicleClass> = None;

    egui::Window::new(tr!("F8 - Select Vehicle Type"))
        .id(egui::Id::unique("openworkshop_vehicle_type_modal"))
        .open(&mut keep_open)
        .default_size(egui::vec2(520.0, 360.0))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(tr!("Filter the Model Selection catalog by vehicle class:"))
                    .color(pal.text_muted),
            );
            ui.add_space(6.0);

            for &vclass in VehicleClass::ALL {
                let cnt = cat.count_for_vehicle_class(vclass);
                let sel = current == vclass;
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
                let sub_fg = if sel {
                    pal.selection_fg
                } else {
                    pal.text_muted
                };
                let resp = egui::Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(
                        if sel { 1.6 } else { 1.0 },
                        if sel { pal.selection_bg } else { pal.button_border },
                    ))
                    .corner_radius(CornerRadius::same(3))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(vclass.label()).strong().size(14.0).color(fg));
                                ui.label(RichText::new(vclass.description()).size(11.5).color(sub_fg));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                badge_pill(
                                    ui,
                                    &tr_format!("{cnt} engines", cnt = cnt),
                                    if sel { pal.banner_bg } else { pal.accordion_open_bg },
                                    if sel { pal.banner_fg } else { pal.accent_blue },
                                );
                            });
                        });
                    })
                    .response
                    .interact(egui::Sense::click());
                if resp.clicked() {
                    chosen = Some(vclass);
                }
                ui.add_space(4.0);
            }
        });

    *open = keep_open && chosen.is_none();
    chosen
}

/// F1 - Context-Sensitive Help & Official High-Voltage / Gas Safety Guide.
pub fn show_help_modal(
    ctx: &egui::Context,
    pal: &Palette,
    cat: Option<&Catalog>,
    open: &mut bool,
    context_title: &str,
    context_tips: &[&str],
) {
    if !*open {
        return;
    }
    let mut keep_open = *open;

    egui::Window::new(tr_format!("F1 - Help: {context_title}", context_title = context_title))
        .id(egui::Id::unique("openworkshop_help_modal"))
        .open(&mut keep_open)
        .default_size(egui::vec2(640.0, 480.0))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .collapsible(false)
        .show(ctx, |ui| {
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::new()
                    .fill(pal.accordion_open_bg)
                    .stroke(Stroke::new(1.0, pal.frame_border))
                    .corner_radius(CornerRadius::same(3))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(
                            RichText::new(tr_format!("Current Screen: {context_title}", context_title = context_title))
                                .strong()
                                .size(14.5)
                                .color(pal.accent_blue),
                        );
                        ui.add_space(4.0);
                        for tip in context_tips {
                            ui.label(format!("• {tip}"));
                        }
                    });

                ui.add_space(8.0);
                ui.label(
                    RichText::new(tr!("Function Keys & Navigation"))
                        .strong()
                        .size(14.0)
                        .color(pal.accent_blue),
                );
                egui::Grid::new("help_keys_grid")
                    .striped(true)
                    .spacing([14.0, 4.0])
                    .show(ui, |ui| {
                        help_key_row(ui, "F1", tr!("Open this context-sensitive Help & Safety guide"));
                        help_key_row(ui, "F2", tr!("Global Diagnostic Trouble Code (DTC) lookup across all codes"));
                        help_key_row(ui, "F3", tr!("Set-up: AutoData Directory, Classic/Dark theme, UI scale, labour rate"));
                        help_key_row(ui, "F4", tr!("Return to 4-column Model Selection"));
                        help_key_row(ui, "F5 / Ctrl+K", tr!("Quick Search by engine code, make, model, or MID"));
                        help_key_row(ui, "F6", tr!("20x Recent Vehicles quick switcher"));
                        help_key_row(ui, "F8", tr!("Vehicle Type filter (Cars / Vans / Trucks / Tractors / EV-Hybrid)"));
                        help_key_row(ui, "F9", tr!("Catalog coverage statistics & directory info"));
                        help_key_row(ui, "F11", tr!("Toggle borderless fullscreen mode"));
                        help_key_row(ui, "Ctrl+F10", tr!("Electrical & Wiring Reference: DIN 72552, Abbreviations, Wire Colours"));
                        help_key_row(ui, "Ctrl+F11", tr!("Warning Symbols (WLS), AC Pressure Diagnosis, Alignment Notes"));
                        help_key_row(ui, "Enter / Esc", tr!("Confirm vehicle selection / close popup or navigate back"));
                    });

                if let Some(c) = cat {
                    if !c.general_ref.safety_warnings.is_empty() {
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(tr!("Official Workshop Safety Notices (EV / Hybrid / Gas)"))
                                .strong()
                                .size(14.0)
                                .color(pal.badge_red),
                        );
                        ui.add_space(4.0);
                        for warn in &c.general_ref.safety_warnings {
                            egui::Frame::new()
                                .fill(pal.warn_bg)
                                .stroke(Stroke::new(1.0, pal.warn_border))
                                .corner_radius(CornerRadius::same(3))
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(
                                        RichText::new(&warn.title)
                                            .strong()
                                            .size(13.0)
                                            .color(pal.warn_fg),
                                    );
                                    for p in &warn.paragraphs {
                                        ui.label(
                                            RichText::new(p).size(12.0).color(pal.text_primary),
                                        );
                                    }
                                });
                            ui.add_space(5.0);
                        }
                    }
                }
            });
        });

    *open = keep_open;
}

fn help_key_row(ui: &mut Ui, key: &str, desc: &str) {
    ui.label(RichText::new(key).strong().monospace());
    ui.label(desc);
    ui.end_row();
}

fn stat_row(ui: &mut Ui, pal: &Palette, label: &str, value: &str) {
    ui.label(label);
    ui.label(
        RichText::new(value)
            .strong()
            .monospace()
            .color(pal.accent_blue),
    );
    ui.end_row();
}
