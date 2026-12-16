pub mod categories;
pub mod common;
pub mod doc_reader;
pub mod dtc;
pub mod illustrations;
pub mod model_select;
pub mod repair_times;
pub mod service;
pub mod tech_data;
pub mod timing;
pub mod tyres;

use crate::config::{resolve_autodata_dir, AppConfig};
use crate::data::models::{
    DirectGraphicLink, DocView, DtcDetail, MidLinks, RtRecord, ServiceScheduleRecord,
    TdSheetRecord, TpRecord,
};
use crate::data::parsers::derive_torque_and_fluid_cards;
use crate::data::Catalog;
use crate::icons::{IconAtlas, IconId};
use crate::theme::{apply_theme, Palette};
use categories::{show_category_grid, CategoryKind};
use common::UiAction;
use doc_reader::{show_doc_list_reader, DocReaderState};
use dtc::{
    render_dtc_detail, show_global_dtc_screen, show_help_modal, show_info_modal,
    show_quick_search_modal, show_recent_vehicles_modal, show_setup_modal,
    show_vehicle_type_modal, DtcBrowserState, SetupAction,
};
use egui::{Color32, CornerRadius, FontId, RichText, Sense, Stroke, Ui, Vec2};
use illustrations::{
    show_service_illustrations, show_zoom_viewer_window, ImageCache, ServiceIllustrationsState,
    ZoomViewerState,
};
use model_select::{show_model_selection, ModelSelectAction, ModelSelectState};
use repair_times::{show_repair_times, RepairTimesState};
use serde_json::Value;
use service::{show_service_module, ServiceState};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{mpsc, Arc};
use tech_data::{show_tech_data, TechDataState};
use timing::{show_timing_module, TimingState};
use tyres::{show_tyres_module, TyresState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    ModelSelection,
    ChooseCategory,
    Module(CategoryKind),
    GlobalDtc,
    GlobalReference,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ReferenceTab {
    #[default]
    WarningLamps,
    WiringHelp,
    Abbreviations,
    WireColours,
    AcPressure,
    AlignmentNotes,
}

enum LoadMessage {
    Progress(String),
    Ready(Arc<Catalog>),
    Error(String),
}

/// Lazily populated data bundle for one active vehicle MID read directly from `.IDF` archives.
struct VehicleBundle {
    mid: String,
    links: MidLinks,
    timing_drive: Option<String>,

    td_sheets: Option<Vec<TdSheetRecord>>,
    wa_sheets: Option<Vec<TdSheetRecord>>,
    torque_specs: Option<Vec<Value>>,
    fluid_specs: Option<Vec<Value>>,
    tp_records: Option<Vec<TpRecord>>,
    tpms_docs: Option<Vec<DocView>>,
    schedules: Option<Vec<ServiceScheduleRecord>>,
    si_docs: Option<Vec<DocView>>,
    sgsum_docs: Option<Vec<DocView>>,
    rt_records: Option<Vec<RtRecord>>,
    timing_procs: Option<Vec<Value>>,
    tb_docs: Option<Vec<DocView>>,
    docs_by_cat: HashMap<CategoryKind, Vec<DocView>>,
}

impl VehicleBundle {
    fn init(cat: &Catalog, mid: &str) -> Self {
        let links = cat.idf.read_mid_links(mid);
        let timing_drive = links.timing_drive_hint.clone().or_else(|| {
            links.keys("tb").first().map(|k| {
                let up = k.to_uppercase();
                if up.ends_with("CH") {
                    "timing-chain".to_string()
                } else if up.ends_with("GR") {
                    "timing-gears".to_string()
                } else {
                    "timing-belt".to_string()
                }
            })
        });

        Self {
            mid: mid.to_string(),
            links,
            timing_drive,
            td_sheets: None,
            wa_sheets: None,
            torque_specs: None,
            fluid_specs: None,
            tp_records: None,
            tpms_docs: None,
            schedules: None,
            si_docs: None,
            sgsum_docs: None,
            rt_records: None,
            timing_procs: None,
            tb_docs: None,
            docs_by_cat: HashMap::new(),
        }
    }

    fn ensure_loaded(&mut self, cat: &Catalog, kind: CategoryKind) {
        match kind {
            CategoryKind::TechnicalData => {
                if self.td_sheets.is_none() {
                    let sheets: Vec<TdSheetRecord> = self
                        .links
                        .keys("td")
                        .iter()
                        .filter_map(|k| cat.load_td_or_wa(false, k, &self.mid))
                        .collect();
                    let (torques, fluids) = derive_torque_and_fluid_cards(&sheets, |root| {
                        cat.labels_for_root(root).0
                    });
                    self.td_sheets = Some(sheets);
                    self.torque_specs = Some(torques);
                    self.fluid_specs = Some(fluids);
                }
            }
            CategoryKind::WheelAlignment => {
                if self.wa_sheets.is_none() {
                    let sheets = self
                        .links
                        .keys("wa")
                        .iter()
                        .filter_map(|k| cat.load_td_or_wa(true, k, &self.mid))
                        .collect();
                    self.wa_sheets = Some(sheets);
                }
            }
            CategoryKind::TyrePressures => {
                if self.tp_records.is_none() {
                    let recs = self
                        .links
                        .keys("tp")
                        .iter()
                        .filter_map(|k| cat.load_tp(k))
                        .collect();
                    self.tp_records = Some(recs);
                }
                if self.tpms_docs.is_none() {
                    let docs = self
                        .links
                        .keys("tpms")
                        .iter()
                        .filter_map(|k| cat.load_doc("TPMS", k))
                        .collect();
                    self.tpms_docs = Some(docs);
                }
            }
            CategoryKind::ServiceSchedules => {
                if self.schedules.is_none() {
                    let sc = self
                        .links
                        .keys("sgint")
                        .iter()
                        .filter_map(|k| cat.load_service_schedule(k))
                        .collect();
                    self.schedules = Some(sc);
                }
                if self.si_docs.is_none() {
                    let docs = self
                        .links
                        .keys("si")
                        .iter()
                        .filter_map(|k| cat.load_doc("SI", k))
                        .collect();
                    self.si_docs = Some(docs);
                }
                if self.sgsum_docs.is_none() {
                    let docs = self
                        .links
                        .keys("sgsum")
                        .iter()
                        .filter_map(|k| cat.load_doc("SGSUM", k))
                        .collect();
                    self.sgsum_docs = Some(docs);
                }
            }
            CategoryKind::RepairTimes => {
                if self.rt_records.is_none() {
                    let mut recs = Vec::new();
                    for k in self.links.keys("rt") {
                        if let Some(r) = cat.load_rt(false, k) {
                            recs.push(r);
                        }
                    }
                    for k in self.links.keys("rtincjob") {
                        if let Some(r) = cat.load_rt(true, k) {
                            recs.push(r);
                        }
                    }
                    self.rt_records = Some(recs);
                }
            }
            CategoryKind::Timing => {
                if self.timing_procs.is_none() {
                    let mut procs = Vec::new();
                    let mut tb_docs = Vec::new();
                    for k in self.links.keys("tb") {
                        if let Some((proc_val, doc)) = cat.load_tb(k) {
                            procs.push(proc_val);
                            tb_docs.push(doc);
                        }
                    }
                    self.timing_procs = Some(procs);
                    self.tb_docs = Some(tb_docs);
                }
            }
            CategoryKind::ServiceIllustrations => {}
            other => {
                if self.docs_by_cat.contains_key(&other) {
                    return;
                }
                let mut docs = Vec::new();
                match other {
                    CategoryKind::KnownFixes => {
                        load_linked_docs(cat, &self.links, "tsb", "TSB", &mut docs);
                    }
                    CategoryKind::EpbAndBattery => {
                        load_linked_docs(cat, &self.links, "epb", "EPB", &mut docs);
                        load_linked_docs(cat, &self.links, "bd", "BD", &mut docs);
                    }
                    CategoryKind::KeyProgramming => {
                        load_linked_docs(cat, &self.links, "kp", "KP", &mut docs);
                    }
                    CategoryKind::GuidedDiagnostics => {
                        load_linked_docs(cat, &self.links, "guideddiag", "GUIDEDDIAG", &mut docs);
                    }
                    CategoryKind::DiagnosticTroubleCodes => {
                        load_linked_docs(cat, &self.links, "dtcdocs", "DTC", &mut docs);
                    }
                    CategoryKind::EmComponentTesting => {
                        load_linked_docs(cat, &self.links, "em", "EM", &mut docs);
                        load_linked_docs(cat, &self.links, "emgen", "EMGEN", &mut docs);
                    }
                    CategoryKind::EmPinData => {
                        load_linked_docs(cat, &self.links, "po", "PO", &mut docs);
                    }
                    CategoryKind::EmTroubleShooter => {
                        load_linked_docs(cat, &self.links, "emts", "EMTS", &mut docs);
                        load_linked_docs(cat, &self.links, "sl", "SL", &mut docs);
                    }
                    CategoryKind::Airbags => {
                        load_linked_docs(cat, &self.links, "srs", "SRS", &mut docs);
                        load_linked_docs(cat, &self.links, "sd", "SD", &mut docs);
                    }
                    CategoryKind::AirConditioning => {
                        load_linked_docs(cat, &self.links, "ac", "AC", &mut docs);
                        for k in cat.idf.family_keys("DIAPRESS") {
                            if let Some(d) = cat.load_doc("DIAPRESS", &k) {
                                docs.push(d);
                            }
                        }
                    }
                    CategoryKind::Abs => {
                        load_linked_docs(cat, &self.links, "abs", "ABS", &mut docs);
                    }
                    CategoryKind::ComponentLocations => {
                        load_linked_docs(cat, &self.links, "ecl", "ECL", &mut docs);
                    }
                    CategoryKind::WiringDiagrams => {
                        load_linked_docs(cat, &self.links, "wd", "WD", &mut docs);
                    }
                    _ => {}
                }
                self.docs_by_cat.insert(other, docs);
            }
        }
    }

    fn direct_graphics_for(&self, kind: CategoryKind) -> &[DirectGraphicLink] {
        let key = match kind {
            CategoryKind::EpbAndBattery => "bd",
            CategoryKind::DiagnosticTroubleCodes => "dtcdocs",
            CategoryKind::EmComponentTesting => "em",
            CategoryKind::Airbags => "srs",
            CategoryKind::AirConditioning => "ac",
            CategoryKind::Abs => "abs",
            CategoryKind::ComponentLocations => "ecl",
            CategoryKind::WiringDiagrams => "wd",
            _ => return &[],
        };
        self.links.type2_gfx.get(key).map_or(&[], Vec::as_slice)
    }
}

fn load_linked_docs(
    cat: &Catalog,
    links: &MidLinks,
    link_cat: &str,
    family: &str,
    out: &mut Vec<DocView>,
) {
    for k in links.keys(link_cat) {
        if let Some(d) = cat.load_doc(family, k) {
            out.push(d);
        }
    }
}

pub struct OpenWorkshopApp {
    config: AppConfig,
    autodata_dir: PathBuf,
    setup_dir_buf: String,
    setup_key_buf: String,
    loading_key: Option<String>,
    loading_persist: bool,
    setup_close_on_ready: bool,
    catalog: Option<Arc<Catalog>>,
    loader_rx: Option<mpsc::Receiver<LoadMessage>>,
    load_status: String,
    load_error: Option<String>,
    icons: IconAtlas,
    img_cache: ImageCache,

    screen: Screen,
    history: Vec<Screen>,
    pending_open_mid: Option<String>,
    pending_open_cat: Option<CategoryKind>,
    active_bundle: Option<VehicleBundle>,
    preview_bundle: Option<VehicleBundle>,

    // Per-view states
    model_select: ModelSelectState,
    tech_state: TechDataState,
    wa_state: TechDataState,
    service_state: ServiceState,
    rt_state: RepairTimesState,
    tyres_state: TyresState,
    timing_state: TimingState,
    service_ill_state: ServiceIllustrationsState,
    doc_readers: HashMap<CategoryKind, DocReaderState>,
    dtc_browser: DtcBrowserState,

    // Global Reference Banks (Ctrl+F10 Wiring/Abbreviations/Colours + Ctrl+F11 Warning Symbols)
    ref_tab: ReferenceTab,
    ref_docs_cache: HashMap<ReferenceTab, Vec<DocView>>,
    ref_reader: DocReaderState,
    abbrev_filter: String,

    // Modals & overlays
    zoom_viewer: ZoomViewerState,
    show_help: bool,
    show_search: bool,
    search_query: String,
    show_recent: bool,
    show_vehicle_type: bool,
    show_setup: bool,
    show_info: bool,
    inline_dtc_popup: Option<DtcDetail>,
    export_toast: Option<String>,
}

impl OpenWorkshopApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        cli_autodata_dir: Option<PathBuf>,
        open_mid: Option<String>,
        open_cat: Option<CategoryKind>,
        cli_theme: Option<crate::config::AppTheme>,
    ) -> Self {
        let mut config = AppConfig::load();
        if let Some(t) = cli_theme {
            config.theme = t;
        }
        let autodata_dir = resolve_autodata_dir(cli_autodata_dir, &config);
        apply_theme(&cc.egui_ctx, config.theme, config.ui_scale);
        let icons = IconAtlas::load(&cc.egui_ctx);

        let initial_key = config.archive_key.clone();
        let mut app = Self {
            setup_dir_buf: autodata_dir.display().to_string(),
            setup_key_buf: initial_key.clone().unwrap_or_default(),
            loading_key: initial_key.clone(),
            loading_persist: false,
            setup_close_on_ready: false,
            config,
            autodata_dir: autodata_dir.clone(),
            catalog: None,
            loader_rx: None,
            load_status: tr!("Starting OpenWorkshop...").to_string(),
            load_error: None,
            icons,
            img_cache: ImageCache::default(),
            screen: Screen::ModelSelection,
            history: Vec::new(),
            pending_open_mid: open_mid,
            pending_open_cat: open_cat,
            active_bundle: None,
            preview_bundle: None,
            model_select: ModelSelectState::default(),
            tech_state: TechDataState::default(),
            wa_state: TechDataState::default(),
            service_state: ServiceState::default(),
            rt_state: RepairTimesState::default(),
            tyres_state: TyresState::default(),
            timing_state: TimingState::default(),
            service_ill_state: ServiceIllustrationsState::default(),
            doc_readers: HashMap::new(),
            dtc_browser: DtcBrowserState::default(),
            ref_tab: ReferenceTab::WarningLamps,
            ref_docs_cache: HashMap::new(),
            ref_reader: DocReaderState::default(),
            abbrev_filter: String::new(),
            zoom_viewer: ZoomViewerState::default(),
            show_help: false,
            show_search: false,
            search_query: String::new(),
            show_recent: false,
            show_vehicle_type: false,
            show_setup: false,
            show_info: false,
            inline_dtc_popup: None,
            export_toast: None,
        };
        app.start_loading(autodata_dir, initial_key, false, false, cc.egui_ctx.clone());
        app
    }

    fn start_loading(
        &mut self,
        dir: PathBuf,
        archive_key: Option<String>,
        persist_on_success: bool,
        close_setup_on_ready: bool,
        ctx: egui::Context,
    ) {
        self.setup_dir_buf = dir.display().to_string();
        self.loading_key = archive_key.clone();
        self.loading_persist = persist_on_success;
        self.setup_close_on_ready = close_setup_on_ready;
        self.load_error = None;
        self.load_status = tr_format!("Reading .IDF archives from {}...", dir.display());

        let (tx, rx) = mpsc::channel();
        self.loader_rx = Some(rx);
        let ctx_bg = ctx.clone();
        std::thread::spawn(move || {
            let tx_p = tx.clone();
            let ctx_p = ctx_bg.clone();
            let res = Catalog::load_with_key(&dir, archive_key.as_deref(), move |msg| {
                let _ = tx_p.send(LoadMessage::Progress(msg.to_string()));
                ctx_p.request_repaint();
            });
            match res {
                Ok(cat) => {
                    let _ = tx.send(LoadMessage::Ready(Arc::new(cat)));
                }
                Err(err) => {
                    let _ = tx.send(LoadMessage::Error(err));
                }
            }
            ctx_bg.request_repaint();
        });
        ctx.request_repaint();
    }

    fn poll_loader(&mut self, ctx: &egui::Context) {
        let mut finished = false;
        let mut ready_to_open: Option<(String, Screen)> = None;
        if let Some(ref rx) = self.loader_rx {
            loop {
                match rx.try_recv() {
                    Ok(LoadMessage::Progress(s)) => self.load_status = s,
                    Ok(LoadMessage::Ready(cat)) => {
                        self.autodata_dir = cat.autodata_dir.clone();
                        self.setup_dir_buf = self.autodata_dir.display().to_string();
                        if self.loading_persist {
                            self.config.autodata_dir = Some(self.autodata_dir.clone());
                            self.config.archive_key = self
                                .loading_key
                                .clone()
                                .filter(|s| !s.trim().is_empty());
                            self.config.save();
                        }
                        self.active_bundle = None;
                        self.preview_bundle = None;
                        self.ref_docs_cache.clear();
                        self.img_cache = ImageCache::default();
                        self.model_select = ModelSelectState::default();
                        self.model_select.ensure_valid(&cat);
                        if let Some(ref mid) = self.model_select.selected_mid {
                            self.preview_bundle = Some(VehicleBundle::init(&cat, mid));
                        }
                        self.catalog = Some(cat);
                        self.load_error = None;
                        self.screen = Screen::ModelSelection;
                        self.history.clear();
                        if self.setup_close_on_ready {
                            self.show_setup = false;
                            self.setup_close_on_ready = false;
                        }
                        if let Some(mid) = self.pending_open_mid.take() {
                            let target = self
                                .pending_open_cat
                                .take()
                                .map(Screen::Module)
                                .unwrap_or(Screen::ChooseCategory);
                            ready_to_open = Some((mid, target));
                        }
                        finished = true;
                        break;
                    }
                    Ok(LoadMessage::Error(err)) => {
                        self.load_error = Some(err);
                        self.setup_close_on_ready = false;
                        finished = true;
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.load_error =
                            Some(tr!("Archive loader thread stopped unexpectedly.").to_string());
                        self.setup_close_on_ready = false;
                        finished = true;
                        break;
                    }
                }
            }
        }
        if finished {
            self.loader_rx = None;
        } else if self.loader_rx.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        if let Some((mid, target)) = ready_to_open {
            self.activate_vehicle(&mid, target);
        }
    }

    fn navigate_to(&mut self, next: Screen) {
        if self.screen != next {
            self.history.push(self.screen);
            if self.history.len() > 32 {
                self.history.remove(0);
            }
            self.screen = next;
        }
    }

    fn navigate_back(&mut self) {
        if let Some(prev) = self.history.pop() {
            self.screen = prev;
        } else {
            self.screen = match self.screen {
                Screen::Module(_) => Screen::ChooseCategory,
                _ => Screen::ModelSelection,
            };
        }
    }

    fn activate_vehicle(&mut self, mid: &str, target: Screen) {
        let Some(cat) = self.catalog.clone() else {
            return;
        };
        if self
            .active_bundle
            .as_ref()
            .is_none_or(|b| b.mid != mid)
        {
            let bundle = if self.preview_bundle.as_ref().is_some_and(|b| b.mid == mid) {
                self.preview_bundle.take().unwrap()
            } else {
                VehicleBundle::init(&cat, mid)
            };
            self.active_bundle = Some(bundle);
            self.tech_state = TechDataState::default();
            self.wa_state = TechDataState::default();
            self.service_state = ServiceState::default();
            self.rt_state = RepairTimesState::default();
            self.tyres_state = TyresState::default();
            self.timing_state = TimingState::default();
            self.service_ill_state = ServiceIllustrationsState::default();
            self.doc_readers.clear();
        }
        self.model_select.jump_to_mid(&cat, mid);
        self.config.record_recent_mid(mid);
        if let Screen::Module(kind) = target {
            if let Some(ref mut bundle) = self.active_bundle {
                bundle.ensure_loaded(&cat, kind);
            }
        }
        self.navigate_to(target);
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input();
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Escape) {
                if self.zoom_viewer.open {
                    self.zoom_viewer.open = false;
                } else if self.inline_dtc_popup.is_some() {
                    self.inline_dtc_popup = None;
                } else if self.show_help {
                    self.show_help = false;
                } else if self.show_search {
                    self.show_search = false;
                } else if self.show_recent {
                    self.show_recent = false;
                } else if self.show_vehicle_type {
                    self.show_vehicle_type = false;
                } else if self.show_setup {
                    self.show_setup = false;
                } else if self.show_info {
                    self.show_info = false;
                } else {
                    self.navigate_back();
                }
            }
            if i.key_pressed(egui::Key::F1) {
                self.show_help = !self.show_help;
            }
            if i.key_pressed(egui::Key::F2) {
                self.navigate_to(Screen::GlobalDtc);
            }
            if i.key_pressed(egui::Key::F3) {
                self.show_setup = !self.show_setup;
            }
            if i.key_pressed(egui::Key::F4) {
                self.navigate_to(Screen::ModelSelection);
            }
            if i.key_pressed(egui::Key::F5) || (i.modifiers.command && i.key_pressed(egui::Key::K)) {
                self.show_search = true;
            }
            if i.key_pressed(egui::Key::F6) && !typing {
                self.show_recent = !self.show_recent;
            }
            if i.key_pressed(egui::Key::F8) {
                self.show_vehicle_type = !self.show_vehicle_type;
            }
            if i.key_pressed(egui::Key::F9) {
                self.show_info = !self.show_info;
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::F10) {
                self.ref_tab = ReferenceTab::WiringHelp;
                self.navigate_to(Screen::GlobalReference);
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::F11) {
                self.ref_tab = ReferenceTab::WarningLamps;
                self.navigate_to(Screen::GlobalReference);
            } else if !i.modifiers.ctrl && !i.modifiers.alt && i.key_pressed(egui::Key::F11) {
                self.config.borderless_fullscreen = !self.config.borderless_fullscreen;
                self.config.save();
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(
                    self.config.borderless_fullscreen,
                ));
            }
        });
    }

    fn active_or_preview_mid(&self) -> Option<&str> {
        match self.screen {
            Screen::ModelSelection => self
                .model_select
                .selected_mid
                .as_deref()
                .or_else(|| self.active_bundle.as_ref().map(|b| b.mid.as_str())),
            _ => self
                .active_bundle
                .as_ref()
                .map(|b| b.mid.as_str())
                .or(self.model_select.selected_mid.as_deref()),
        }
    }

    fn export_current_view(&mut self) {
        let Some(ref cat) = self.catalog else { return };
        let Some(ref bundle) = self.active_bundle else { return };
        let Some(eng) = cat.engine(&bundle.mid) else { return };

        let mut md = tr_format!(
            "# OpenWorkshop Technical Sheet\n\n- **Vehicle:** {}\n- **Engine Code:** {}\n- **Power:** {}\n- **MID:** `{}`\n\n",
            eng.banner_title(),
            eng.ecode,
            eng.power,
            eng.mid
        );

        match self.screen {
            Screen::Module(CategoryKind::TechnicalData) => {
                if let Some(ref sheets) = bundle.td_sheets {
                    for s in sheets {
                        let (labels, _) = cat.labels_for_root(&s.root);
                        md.push_str(&tr_format!(
                            "## Technical Data (Sheet #{})\n\n| Item | Unit | Value |\n|---|---|---|\n",
                            s.key
                        ));
                        for (&iid, val) in &s.items {
                            let lbl = labels.get(&iid).map(|l| l.label.as_str()).unwrap_or("Item");
                            let unit = labels.get(&iid).map(|l| l.right.as_str()).unwrap_or("");
                            md.push_str(&format!("| {lbl} | {unit} | {val} |\n"));
                        }
                        md.push('\n');
                    }
                }
            }
            Screen::Module(CategoryKind::WheelAlignment) => {
                if let Some(ref sheets) = bundle.wa_sheets {
                    for s in sheets {
                        let (labels, _) = cat.labels_for_root(&s.root);
                        md.push_str(&tr_format!(
                            "## Wheel Alignment (Sheet #{})\n\n| Item | Unit | Value |\n|---|---|---|\n",
                            s.key
                        ));
                        for (&iid, val) in &s.items {
                            let lbl = labels.get(&iid).map(|l| l.label.as_str()).unwrap_or("Item");
                            let unit = labels.get(&iid).map(|l| l.right.as_str()).unwrap_or("");
                            md.push_str(&format!("| {lbl} | {unit} | {val} |\n"));
                        }
                        md.push('\n');
                    }
                }
            }
            Screen::Module(CategoryKind::ServiceSchedules) => {
                if let Some(ref scheds) = bundle.schedules {
                    for sc in scheds {
                        md.push_str(&tr_format!("## Service Schedule `{}`\n\n", sc.key));
                        for srv in &sc.services {
                            md.push_str(&tr_format!(
                                "### Seq {} - {} km / {} mi / {} months (Std time: {} h)\n\n",
                                srv.seq, srv.kms, srv.miles, srv.months, srv.std_time
                            ));
                            if let Some(ops) = sc.operations.get(&srv.seq) {
                                for op in ops {
                                    md.push_str(&format!("- [ ] {}\n", op.op_text));
                                    if let Some(ref n) = op.note {
                                        md.push_str(&tr_format!("  - *Note:* {n}\n", n = n));
                                    }
                                }
                            }
                            md.push('\n');
                        }
                    }
                }
            }
            Screen::Module(kind) => {
                if let Some(docs) = bundle.docs_by_cat.get(&kind) {
                    for d in docs {
                        md.push_str(&format!("## {} ({})\n\n", d.title, d.key));
                        if let Some(blocks) = d.raw.get("blocks").and_then(Value::as_array) {
                            for blk in blocks {
                                if let Some(t) = blk.get("text").and_then(Value::as_str) {
                                    md.push_str(&format!("{t}\n\n"));
                                } else if let Some(cells) = blk.get("cells").and_then(Value::as_array) {
                                    let row: Vec<&str> =
                                        cells.iter().filter_map(Value::as_str).collect();
                                    md.push_str(&format!("| {} |\n", row.join(" | ")));
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }

        let default_name = format!("openworkshop_{}_sheet.md", eng.mid);
        if let Some(dest) = rfd::FileDialog::new()
            .set_file_name(default_name)
            .add_filter(tr!("Markdown Sheet"), &["md"])
            .save_file()
        {
            match std::fs::write(&dest, md) {
                Ok(_) => self.export_toast = Some(tr_format!("Exported: {}", dest.display())),
                Err(e) => self.export_toast = Some(tr_format!("Export failed: {e}", e = e)),
            }
        }
    }

    fn render_top_toolbar(&mut self, ui: &mut Ui, pal: &Palette) {
        let active_mid = self.active_or_preview_mid().map(str::to_string);

        let toolbar_bundle = active_mid.as_deref().and_then(|m| {
            if self.active_bundle.as_ref().is_some_and(|b| b.mid == m) {
                self.active_bundle.as_ref()
            } else if self.preview_bundle.as_ref().is_some_and(|b| b.mid == m) {
                self.preview_bundle.as_ref()
            } else {
                None
            }
        });
        let timing_drive = toolbar_bundle.and_then(|b| b.timing_drive.clone());
        let links_opt = toolbar_bundle.map(|b| b.links.clone());

        let mut pending_nav_cat: Option<CategoryKind> = None;

        egui::Frame::new()
            .fill(pal.panel_bg)
            .stroke(Stroke::new(1.0, pal.button_border))
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;

                    if let Some(tex) = self.icons.get(IconId::AppLogo, true) {
                        ui.image((tex.id(), Vec2::splat(24.0)));
                    }
                    let screen_label = match self.screen {
                        Screen::ModelSelection => tr!("OpenWorkshop - Model selection"),
                        Screen::ChooseCategory => tr!("Choose data category"),
                        Screen::Module(k) => k.short_title(timing_drive.as_deref()),
                        Screen::GlobalDtc => tr!("Diagnostic trouble codes"),
                        Screen::GlobalReference => tr!("Warning symbols & references"),
                    };
                    ui.label(
                        RichText::new(screen_label)
                            .strong()
                            .size(13.0)
                            .color(pal.text_primary),
                    );
                    ui.separator();

                    if toolbar_nav_btn(ui, pal, "|◀", tr!("Model Selection (F4)")) {
                        self.navigate_to(Screen::ModelSelection);
                    }
                    if toolbar_nav_btn(ui, pal, "◀", tr!("Back (Esc)")) {
                        self.navigate_back();
                    }
                    ui.add_space(4.0);

                    if let Some(ref links) = links_opt {
                        for &kind in CategoryKind::TOOLBAR_ORDER {
                            let cnt = kind.count_for(links);
                            let enabled = cnt > 0;
                            let is_cur = self.screen == Screen::Module(kind);
                            let icon_id = kind.icon(timing_drive.as_deref());
                            let (rect, resp) = ui.allocate_exact_size(
                                Vec2::splat(26.0),
                                if enabled { Sense::click() } else { Sense::hover() },
                            );
                            let p = ui.painter();
                            if let Some(tex) = self.icons.get(icon_id, enabled) {
                                p.image(
                                    tex.id(),
                                    rect.shrink(1.5),
                                    egui::Rect::from_min_max(
                                        egui::Pos2::ZERO,
                                        egui::pos2(1.0, 1.0),
                                    ),
                                    Color32::WHITE,
                                );
                            }
                            let border = if is_cur {
                                Stroke::new(2.0, pal.selection_bg)
                            } else if enabled && resp.hovered() {
                                Stroke::new(1.5, pal.selection_bg)
                            } else {
                                Stroke::new(0.8, pal.button_border)
                            };
                            p.rect_stroke(
                                rect,
                                CornerRadius::same(2),
                                border,
                                egui::StrokeKind::Inside,
                            );
                            let tip = if enabled {
                                format!("{} ({cnt})", kind.short_title(timing_drive.as_deref()))
                            } else {
                                tr_format!(
                                    "{} - not available",
                                    kind.short_title(timing_drive.as_deref())
                                )
                            };
                            if resp.on_hover_text(tip).clicked() && enabled {
                                pending_nav_cat = Some(kind);
                            }
                        }
                    }
                });
            });

        if let (Some(kind), Some(mid)) = (pending_nav_cat, active_mid) {
            self.activate_vehicle(&mid, Screen::Module(kind));
        }
    }

    fn render_vehicle_banner(&mut self, ui: &mut Ui, pal: &Palette) {
        if matches!(
            self.screen,
            Screen::ModelSelection | Screen::GlobalDtc | Screen::GlobalReference
        ) {
            return;
        }
        let Some(ref cat) = self.catalog else { return };
        let Some(ref bundle) = self.active_bundle else { return };
        let Some(eng) = cat.engine(&bundle.mid) else { return };
        let line1 = tr_format!("Make/Model  : {}", eng.banner_title());
        let mut line2 = tr_format!(
            "Engine code : {}",
            if eng.ecode.is_empty() { "-" } else { &eng.ecode }
        );
        if !eng.power.is_empty() {
            line2.push_str(&tr_format!("     Power: {}", eng.power));
        }
        if !eng.fuel.is_empty() {
            line2.push_str(&tr_format!("     Fuel: {}", eng.fuel_label()));
        }
        if !eng.tun.is_empty() {
            line2.push_str(&tr_format!("     Tuned: {}", eng.tun));
        }
        line2.push_str(&format!("     MID: {}", eng.mid));
        let toast_opt = self.export_toast.clone();
        let in_module = matches!(self.screen, Screen::Module(_));
        let mut do_export = false;
        let mut do_cats = false;

        egui::Frame::new()
            .fill(pal.banner_bg)
            .inner_margin(egui::Margin::symmetric(12, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&line1)
                                .strong()
                                .size(15.0)
                                .color(pal.banner_fg),
                        );
                        ui.label(
                            RichText::new(&line2)
                                .strong()
                                .size(13.5)
                                .color(pal.banner_fg),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if in_module {
                            if ui
                                .button(RichText::new(tr!("Export Sheet")).color(pal.text_primary))
                                .clicked()
                            {
                                do_export = true;
                            }
                            if ui
                                .button(RichText::new(tr!("◀ Categories")).color(pal.text_primary))
                                .clicked()
                            {
                                do_cats = true;
                            }
                        }
                        if let Some(ref toast) = toast_opt {
                            ui.label(RichText::new(toast).size(11.5).color(pal.banner_sub));
                        }
                    });
                });
            });
        if do_export {
            self.export_current_view();
        }
        if do_cats {
            self.navigate_to(Screen::ChooseCategory);
        }
    }

    fn render_bottom_fkey_bar(&mut self, ui: &mut Ui, pal: &Palette) {
        egui::Frame::new()
            .fill(pal.panel_bg)
            .stroke(Stroke::new(1.0, pal.button_border))
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;

                    if fkey_button(
                        ui,
                        pal,
                        &self.icons,
                        IconId::BtnHelp,
                        "F1",
                        tr!("Help & Safety Guide"),
                        self.show_help,
                    ) {
                        self.show_help = !self.show_help;
                    }
                    if fkey_button(
                        ui,
                        pal,
                        &self.icons,
                        IconId::BtnBook,
                        "F2",
                        tr!("DTC Lookup"),
                        self.screen == Screen::GlobalDtc,
                    ) {
                        self.navigate_to(Screen::GlobalDtc);
                    }
                    if fkey_button(
                        ui,
                        pal,
                        &self.icons,
                        IconId::BtnSetup,
                        "F3",
                        tr!("Set-up"),
                        self.show_setup,
                    ) {
                        self.show_setup = !self.show_setup;
                    }
                    if fkey_button(
                        ui,
                        pal,
                        &self.icons,
                        IconId::TechData,
                        "F4",
                        tr!("Vehicles"),
                        self.screen == Screen::ModelSelection,
                    ) {
                        self.navigate_to(Screen::ModelSelection);
                    }
                    if fkey_button(
                        ui,
                        pal,
                        &self.icons,
                        IconId::BtnSearch,
                        "F5",
                        tr!("Search"),
                        self.show_search,
                    ) {
                        self.show_search = true;
                    }
                    if fkey_button(
                        ui,
                        pal,
                        &self.icons,
                        IconId::BtnRecent,
                        "F6",
                        tr!("20x Recent"),
                        self.show_recent,
                    ) {
                        self.show_recent = !self.show_recent;
                    }
                    let vtype_active = self.show_vehicle_type
                        || self.model_select.vehicle_class
                            != crate::data::models::VehicleClass::All;
                    if fkey_button(
                        ui,
                        pal,
                        &self.icons,
                        IconId::BtnVehType,
                        "F8",
                        tr!("Vehicle Type Filter (Cars / Vans / Trucks / Tractors)"),
                        vtype_active,
                    ) {
                        self.show_vehicle_type = !self.show_vehicle_type;
                    }
                    if fkey_button(
                        ui,
                        pal,
                        &self.icons,
                        IconId::BtnInfo,
                        "F9",
                        tr!("Catalog Info"),
                        self.show_info,
                    ) {
                        self.show_info = !self.show_info;
                    }
                    let wiring_ref_active = self.screen == Screen::GlobalReference
                        && matches!(
                            self.ref_tab,
                            ReferenceTab::WiringHelp
                                | ReferenceTab::Abbreviations
                                | ReferenceTab::WireColours
                        );
                    if fkey_button(
                        ui,
                        pal,
                        &self.icons,
                        IconId::BtnWiringRef,
                        "Ctrl+F10",
                        tr!("Electrical & Wiring Reference (DIN 72552, Abbreviations, Wire Colours)"),
                        wiring_ref_active,
                    ) {
                        self.ref_tab = ReferenceTab::WiringHelp;
                        self.navigate_to(Screen::GlobalReference);
                    }
                    let symbols_active = self.screen == Screen::GlobalReference
                        && matches!(
                            self.ref_tab,
                            ReferenceTab::WarningLamps
                                | ReferenceTab::AcPressure
                                | ReferenceTab::AlignmentNotes
                        );
                    if fkey_button(
                        ui,
                        pal,
                        &self.icons,
                        IconId::Wls,
                        "Ctrl+F11",
                        tr!("Warning Symbols & Reference Banks"),
                        symbols_active,
                    ) {
                        self.ref_tab = ReferenceTab::WarningLamps;
                        self.navigate_to(Screen::GlobalReference);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.screen == Screen::ModelSelection {
                            if let Some(mid) = self.model_select.selected_mid.clone() {
                                if fkey_button(
                                    ui,
                                    pal,
                                    &self.icons,
                                    IconId::BtnOk,
                                    "OK",
                                    tr!("Open Vehicle"),
                                    false,
                                ) {
                                    self.activate_vehicle(&mid, Screen::ChooseCategory);
                                }
                            }
                        } else if fkey_button(
                            ui,
                            pal,
                            &self.icons,
                            IconId::BtnOk,
                            "Esc",
                            tr!("Back"),
                            false,
                        ) {
                            self.navigate_back();
                        }
                    });
                });
            });
    }

    fn render_global_reference(&mut self, ui: &mut Ui, pal: &Palette, actions: &mut Vec<UiAction>) {
        let Some(cat) = self.catalog.clone() else { return };
        let prev_tab = self.ref_tab;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(tr!("Global Workshop Reference (Ctrl+F10 / Ctrl+F11)"))
                    .strong()
                    .size(15.0)
                    .color(pal.accent_blue),
            );
            ui.separator();
            ui.selectable_value(
                &mut self.ref_tab,
                ReferenceTab::WiringHelp,
                tr!("Wiring Help & DIN 72552 (Ctrl+F10)"),
            );
            ui.selectable_value(
                &mut self.ref_tab,
                ReferenceTab::Abbreviations,
                tr_format!("Abbreviations ({})", cat.general_ref.abbreviations.len()),
            );
            ui.selectable_value(
                &mut self.ref_tab,
                ReferenceTab::WireColours,
                tr!("Wire Colours & Safety"),
            );
            ui.selectable_value(
                &mut self.ref_tab,
                ReferenceTab::WarningLamps,
                tr!("Warning Symbols (Ctrl+F11)"),
            );
            ui.selectable_value(
                &mut self.ref_tab,
                ReferenceTab::AcPressure,
                tr!("AC Pressure (DIAPRESS)"),
            );
            ui.selectable_value(
                &mut self.ref_tab,
                ReferenceTab::AlignmentNotes,
                tr!("Alignment Notes (WANOTES)"),
            );
        });
        ui.separator();

        if self.ref_tab != prev_tab {
            self.ref_reader = DocReaderState::default();
        }

        match self.ref_tab {
            ReferenceTab::Abbreviations => {
                ui.horizontal(|ui| {
                    ui.label(tr!("Search abbreviation or meaning:"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.abbrev_filter)
                            .desired_width(260.0)
                            .hint_text("e.g. ABS, CAN, ECU, EGR, HO2S, TDC..."),
                    );
                    if !self.abbrev_filter.is_empty() && ui.button(tr!("Clear")).clicked() {
                        self.abbrev_filter.clear();
                    }
                });
                ui.add_space(4.0);
                let q = self.abbrev_filter.trim().to_lowercase();
                let avail_w = (ui.available_width() - 20.0).max(400.0);
                egui::ScrollArea::vertical()
                    .id_salt("ref_abbrev_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::new()
                            .fill(pal.panel_bg)
                            .stroke(Stroke::new(1.0, pal.button_border))
                            .inner_margin(egui::Margin::same(1))
                            .show(ui, |ui| {
                                ui.set_min_width(avail_w);
                                let mut shown = 0usize;
                                for entry in &cat.general_ref.abbreviations {
                                    if !q.is_empty()
                                        && !entry.code.to_lowercase().contains(&q)
                                        && !entry.meaning.to_lowercase().contains(&q)
                                    {
                                        continue;
                                    }
                                    let bg = if shown % 2 == 0 {
                                        pal.zebra_cyan
                                    } else {
                                        pal.zebra_cream
                                    };
                                    shown += 1;
                                    egui::Frame::new()
                                        .fill(bg)
                                        .inner_margin(egui::Margin::symmetric(8, 3))
                                        .show(ui, |ui| {
                                            ui.set_min_width(avail_w - 18.0);
                                            ui.horizontal(|ui| {
                                                ui.allocate_ui_with_layout(
                                                    egui::vec2(140.0, 18.0),
                                                    egui::Layout::left_to_right(egui::Align::Center),
                                                    |ui| {
                                                        ui.set_min_width(140.0);
                                                        ui.label(
                                                            RichText::new(&entry.code)
                                                                .strong()
                                                                .monospace()
                                                                .color(pal.badge_red),
                                                        );
                                                    },
                                                );
                                                ui.label(
                                                    RichText::new(&entry.meaning)
                                                        .color(pal.text_primary),
                                                );
                                            });
                                        });
                                }
                                if shown == 0 {
                                    ui.label(
                                        RichText::new(tr!("No abbreviations match your filter."))
                                            .color(pal.text_muted),
                                    );
                                }
                            });
                    });
                return;
            }
            ReferenceTab::WireColours => {
                egui::ScrollArea::vertical()
                    .id_salt("ref_wirecols_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(tr!("Wiring Diagram Colour Key (WDCOLKEY)"))
                                .strong()
                                .size(14.5)
                                .color(pal.accent_blue),
                        );
                        ui.add_space(4.0);
                        egui::Frame::new()
                            .fill(pal.card_cream)
                            .stroke(Stroke::new(1.0, pal.button_border))
                            .corner_radius(CornerRadius::same(3))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                egui::Grid::new("wdcolkey_grid")
                                    .striped(true)
                                    .spacing([24.0, 6.0])
                                    .show(ui, |ui| {
                                        for chunk in cat.general_ref.wd_colours.chunks(4) {
                                            for item in chunk {
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(&item.code)
                                                            .strong()
                                                            .monospace()
                                                            .color(pal.accent_blue),
                                                    );
                                                    ui.label(format!("= {}", item.name));
                                                });
                                            }
                                            ui.end_row();
                                        }
                                    });
                                if !cat.general_ref.wd_colour_note.is_empty() {
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(&cat.general_ref.wd_colour_note)
                                            .strong()
                                            .size(12.5)
                                            .color(pal.warn_fg),
                                    );
                                }
                            });

                        if !cat.general_ref.safety_warnings.is_empty() {
                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(tr!("High-Voltage EV, Hybrid & Gas Safety Warnings"))
                                    .strong()
                                    .size(14.5)
                                    .color(pal.badge_red),
                            );
                            ui.add_space(4.0);
                            for warn in &cat.general_ref.safety_warnings {
                                egui::Frame::new()
                                    .fill(pal.warn_bg)
                                    .stroke(Stroke::new(1.0, pal.warn_border))
                                    .corner_radius(CornerRadius::same(3))
                                    .inner_margin(egui::Margin::same(10))
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.label(
                                            RichText::new(&warn.title)
                                                .strong()
                                                .size(13.5)
                                                .color(pal.warn_fg),
                                        );
                                        for p in &warn.paragraphs {
                                            ui.label(RichText::new(p).size(12.5));
                                        }
                                    });
                                ui.add_space(6.0);
                            }
                        }
                    });
                return;
            }
            _ => {}
        }

        let tab = self.ref_tab;
        if !self.ref_docs_cache.contains_key(&tab) {
            let fam = match tab {
                ReferenceTab::WarningLamps => Some("WLS"),
                ReferenceTab::WiringHelp => Some("WDCDHLP"),
                ReferenceTab::AcPressure => Some("DIAPRESS"),
                ReferenceTab::AlignmentNotes => Some("WANOTES"),
                ReferenceTab::Abbreviations | ReferenceTab::WireColours => None,
            };
            let docs: Vec<DocView> = fam
                .map(|f| {
                    cat.idf
                        .family_keys(f)
                        .into_iter()
                        .filter_map(|k| cat.load_doc(f, &k))
                        .collect()
                })
                .unwrap_or_default();
            self.ref_docs_cache.insert(tab, docs);
            self.ref_reader = DocReaderState::default();
        }
        let docs = self
            .ref_docs_cache
            .get(&tab)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        show_doc_list_reader(
            ui,
            pal,
            docs,
            &[],
            tr!("Reference Bank"),
            &mut self.ref_reader,
            actions,
        );
    }

    fn help_context(&self) -> (&'static str, Vec<&'static str>) {
        match self.screen {
            Screen::ModelSelection => (
                tr!("Model Selection (F4)"),
                vec![
                    tr!("Pick Year, Manufacturer, Model range, and Engine across the 4 columns, then select an Engine code variant at the bottom."),
                    tr!("Double-click any variant or press Enter / OK to open Choose Data Category."),
                    tr!("Press F8 to filter by Vehicle Type (Cars, Vans, Trucks/HGV, Tractors, or EV/Hybrid/Gas)."),
                    tr!("Press F5 (or Ctrl+K) to jump directly to any vehicle by engine code, model, or MID."),
                    tr!("The top quick-access icon bar previews available data modules live for the highlighted engine."),
                ],
            ),
            Screen::ChooseCategory => (
                tr!("Choose Data Category"),
                vec![
                    tr!("Click any colored module button or icon tile to open that dataset for the active vehicle."),
                    tr!("Recessed/grayed buttons indicate categories not present in the archive for this engine."),
                    tr!("The Timing tile automatically switches between Timing belts, Timing chains, and Timing gears."),
                    tr!("Press Esc or F4 to return to Model Selection."),
                ],
            ),
            Screen::Module(CategoryKind::TechnicalData)
            | Screen::Module(CategoryKind::WheelAlignment) => (
                tr!("Technical Data & Wheel Alignment"),
                vec![
                    tr!("Click 'Complete data list' to expand/collapse every section, or click individual yellow-arrow bars."),
                    tr!("Click yellow warning triangles (!) to expand official inline TDNOTES footnotes."),
                    tr!("Click blue Diagram chips to open the interactive zoom/pan illustration viewer."),
                    tr!("Use the Filter box to search labels, values, and note contents live, or click Export Sheet to save Markdown."),
                ],
            ),
            Screen::Module(CategoryKind::ServiceSchedules) => (
                tr!("Service Schedules & Indicator Reset"),
                vec![
                    tr!("Click any service interval row to expand its 7-phase workshop checklist joined live from SGOPS.IDF."),
                    tr!("Amber notes show official SGNOTES footnotes; '+charge' indicates additional chargeable work."),
                    tr!("Switch to the Service Indicator Reset tab for dashboard reset procedures."),
                ],
            ),
            Screen::Module(CategoryKind::RepairTimes) => (
                tr!("Repair Times & Workshop Estimator"),
                vec![
                    tr!("Check one or more labour operations to calculate total standard hours and estimated workshop cost."),
                    tr!("Adjust the hourly rate inline or set your default currency and rate in F3 Set-up."),
                ],
            ),
            Screen::Module(CategoryKind::ServiceIllustrations) => (
                tr!("Service Illustrations & Zoom Viewer"),
                vec![
                    tr!("Toggle the top checkboxes to filter Drain & refill locations, Serpentine belt routing, Jacking points, Cabin filter, and AC connectors."),
                    tr!("Click any card to open the full Zoom Graphic viewer with mouse-wheel zoom, click-drag pan, hotspot callouts, and PNG export."),
                ],
            ),
            Screen::Module(_) => (
                tr!("Technical Document Reader"),
                vec![
                    tr!("Use the left filter bar and system badges to narrow bulletins or system documents."),
                    tr!("Click blue Diagram chips to inspect schematics and interactive callouts."),
                    tr!("Click highlighted OBD fault code pills (e.g. P0420) to inspect full DTC details in a popup."),
                ],
            ),
            Screen::GlobalDtc => (
                tr!("Global DTC Code Browser (F2)"),
                vec![
                    tr!("Search all OBD-II and manufacturer DTC codes by code prefix or fault description."),
                    tr!("Click any code to inspect cross-referenced vehicle diagnostic documents and jump straight to a matching vehicle."),
                ],
            ),
            Screen::GlobalReference => (
                tr!("Electrical & Workshop Reference Banks (Ctrl+F10 / Ctrl+F11)"),
                vec![
                    tr!("Ctrl+F10 opens Wiring Diagram Help (DIN 72552 terminal codes), searchable Abbreviations, and the Wire Colour Key."),
                    tr!("Ctrl+F11 opens Dashboard Warning Symbols (WLS), AC Pressure Diagnosis (DIAPRESS), and Wheel Alignment Notes (WANOTES)."),
                ],
            ),
        }
    }

    fn process_actions(&mut self, actions: Vec<UiAction>) {
        for act in actions {
            match act {
                UiAction::OpenImage {
                    img_id,
                    title,
                    doc_hint,
                } => {
                    self.zoom_viewer.open_image(img_id, title, doc_hint);
                }
                UiAction::OpenDtc(code) => {
                    if let Some(ref cat) = self.catalog {
                        self.inline_dtc_popup = cat.dtc_detail(&code);
                    }
                }
                UiAction::JumpToMid(mid) => {
                    self.inline_dtc_popup = None;
                    self.activate_vehicle(&mid, Screen::ChooseCategory);
                }
            }
        }
    }
}

impl eframe::App for OpenWorkshopApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_loader(&ctx);
        apply_theme(&ctx, self.config.theme, self.config.ui_scale);
        let pal = Palette::for_theme(self.config.theme);
        self.handle_shortcuts(&ctx);

        let mut actions: Vec<UiAction> = Vec::new();

        egui::Panel::top("openworkshop_top_chrome").show(ui, |ui| {
            self.render_top_toolbar(ui, &pal);
            self.render_vehicle_banner(ui, &pal);
        });

        egui::Panel::bottom("openworkshop_bottom_bar").show(ui, |ui| {
            self.render_bottom_fkey_bar(ui, &pal);
        });

        let mut splash_reset_auto = false;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(pal.app_bg)
                    .inner_margin(egui::Margin::same(8)),
            )
            .show(ui, |ui| {
                let Some(cat) = self.catalog.clone() else {
                    splash_reset_auto = show_splash_screen(
                        ui,
                        &pal,
                        &self.icons,
                        &self.load_status,
                        self.load_error.as_deref(),
                        &mut self.show_setup,
                    );
                    return;
                };

                match self.screen {
                    Screen::ModelSelection => {
                        match show_model_selection(ui, &pal, &cat, &mut self.model_select) {
                            ModelSelectAction::HighlightMid(mid) => {
                                self.preview_bundle = Some(VehicleBundle::init(&cat, &mid));
                            }
                            ModelSelectAction::ConfirmMid(mid) => {
                                self.activate_vehicle(&mid, Screen::ChooseCategory);
                            }
                            ModelSelectAction::OpenVehicleTypeModal => {
                                self.show_vehicle_type = true;
                            }
                            ModelSelectAction::None => {}
                        }
                    }
                    Screen::ChooseCategory => {
                        if let Some(ref bundle) = self.active_bundle {
                            if let Some(chosen) = show_category_grid(
                                ui,
                                &pal,
                                &self.icons,
                                &bundle.links,
                                bundle.timing_drive.as_deref(),
                            ) {
                                let mid = bundle.mid.clone();
                                self.activate_vehicle(&mid, Screen::Module(chosen));
                            }
                        } else {
                            self.screen = Screen::ModelSelection;
                        }
                    }
                    Screen::Module(kind) => {
                        if let Some(ref mut bundle) = self.active_bundle {
                            bundle.ensure_loaded(&cat, kind);
                            match kind {
                                CategoryKind::TechnicalData => {
                                    show_tech_data(
                                        ui,
                                        &pal,
                                        &cat,
                                        false,
                                        bundle.td_sheets.as_deref().unwrap_or(&[]),
                                        bundle.torque_specs.as_deref().unwrap_or(&[]),
                                        bundle.fluid_specs.as_deref().unwrap_or(&[]),
                                        &mut self.tech_state,
                                        &mut actions,
                                    );
                                }
                                CategoryKind::WheelAlignment => {
                                    show_tech_data(
                                        ui,
                                        &pal,
                                        &cat,
                                        true,
                                        bundle.wa_sheets.as_deref().unwrap_or(&[]),
                                        &[],
                                        &[],
                                        &mut self.wa_state,
                                        &mut actions,
                                    );
                                }
                                CategoryKind::ServiceSchedules => {
                                    show_service_module(
                                        ui,
                                        &pal,
                                        &cat,
                                        bundle.schedules.as_deref().unwrap_or(&[]),
                                        bundle.si_docs.as_deref().unwrap_or(&[]),
                                        bundle.sgsum_docs.as_deref().unwrap_or(&[]),
                                        &mut self.service_state,
                                        &mut actions,
                                    );
                                }
                                CategoryKind::RepairTimes => {
                                    show_repair_times(
                                        ui,
                                        &pal,
                                        bundle.rt_records.as_deref().unwrap_or(&[]),
                                        &mut self.config.hourly_rate,
                                        &self.config.currency_symbol,
                                        &mut self.rt_state,
                                    );
                                }
                                CategoryKind::TyrePressures => {
                                    show_tyres_module(
                                        ui,
                                        &pal,
                                        bundle.tp_records.as_deref().unwrap_or(&[]),
                                        bundle.tpms_docs.as_deref().unwrap_or(&[]),
                                        &mut self.tyres_state,
                                        &mut actions,
                                    );
                                }
                                CategoryKind::Timing => {
                                    show_timing_module(
                                        ui,
                                        &pal,
                                        bundle.timing_procs.as_deref().unwrap_or(&[]),
                                        bundle.tb_docs.as_deref().unwrap_or(&[]),
                                        &mut self.timing_state,
                                        &mut actions,
                                    );
                                }
                                CategoryKind::ServiceIllustrations => {
                                    show_service_illustrations(
                                        ui,
                                        &pal,
                                        &cat,
                                        &bundle.links.service_ills,
                                        &mut self.service_ill_state,
                                        &mut self.img_cache,
                                        &mut actions,
                                    );
                                }
                                other => {
                                    let docs = bundle
                                        .docs_by_cat
                                        .get(&other)
                                        .map(Vec::as_slice)
                                        .unwrap_or(&[]);
                                    let gfx = bundle.direct_graphics_for(other);
                                    let reader = self.doc_readers.entry(other).or_default();
                                    show_doc_list_reader(
                                        ui,
                                        &pal,
                                        docs,
                                        gfx,
                                        other.short_title(bundle.timing_drive.as_deref()),
                                        reader,
                                        &mut actions,
                                    );
                                }
                            }
                        }
                    }
                    Screen::GlobalDtc => {
                        show_global_dtc_screen(
                            ui,
                            &pal,
                            &cat,
                            &mut self.dtc_browser,
                            &mut actions,
                        );
                    }
                    Screen::GlobalReference => {
                        self.render_global_reference(ui, &pal, &mut actions);
                    }
                }
            });

        if let Some(cat) = self.catalog.clone() {
            let vlinks = self.active_bundle.as_ref().map(|b| &b.links);
            show_zoom_viewer_window(
                &ctx,
                &pal,
                &cat,
                vlinks,
                &mut self.zoom_viewer,
                &mut self.img_cache,
            );
            show_quick_search_modal(
                &ctx,
                &pal,
                &cat,
                &mut self.show_search,
                &mut self.search_query,
                &mut actions,
            );
            show_recent_vehicles_modal(
                &ctx,
                &pal,
                &cat,
                &mut self.show_recent,
                &self.config.recent_mids,
                &mut actions,
            );
            if let Some(chosen_class) = show_vehicle_type_modal(
                &ctx,
                &pal,
                &cat,
                &mut self.show_vehicle_type,
                self.model_select.vehicle_class,
            ) {
                self.model_select.vehicle_class = chosen_class;
                self.model_select.ensure_valid(&cat);
                if let Some(ref mid) = self.model_select.selected_mid {
                    self.preview_bundle = Some(VehicleBundle::init(&cat, mid));
                }
                self.navigate_to(Screen::ModelSelection);
            }
            show_info_modal(&ctx, &pal, &cat, &mut self.show_info);
        }

        if self.show_help {
            let (help_title, help_tips) = self.help_context();
            show_help_modal(
                &ctx,
                &pal,
                self.catalog.as_deref(),
                &mut self.show_help,
                help_title,
                &help_tips,
            );
        }

        if splash_reset_auto {
            self.config.autodata_dir = None;
            self.config.archive_key = None;
            self.config.save();
            self.setup_key_buf.clear();
            let detected = resolve_autodata_dir(None, &self.config);
            self.start_loading(detected, None, false, true, ctx.clone());
        }

        let current_verinfo = self.catalog.as_ref().and_then(|c| c.verinfo.clone());
        let is_loading = self.loader_rx.is_some();
        let has_catalog = self.catalog.is_some();
        if let Some(setup_act) = show_setup_modal(
            &ctx,
            &mut self.show_setup,
            &mut self.config,
            &self.autodata_dir,
            current_verinfo.as_ref(),
            &mut self.setup_dir_buf,
            &mut self.setup_key_buf,
            is_loading,
            &self.load_status,
            self.load_error.as_deref(),
            has_catalog,
        ) {
            match setup_act {
                SetupAction::Apply { dir, archive_key } => {
                    self.start_loading(dir, archive_key, true, true, ctx.clone());
                }
                SetupAction::ResetAutoDetect => {
                    self.config.autodata_dir = None;
                    self.config.archive_key = None;
                    self.config.save();
                    self.setup_key_buf.clear();
                    let detected = resolve_autodata_dir(None, &self.config);
                    self.start_loading(detected, None, false, true, ctx.clone());
                }
            }
        }

        if let Some(detail) = self.inline_dtc_popup.clone() {
            let mut keep_open = true;
            egui::Window::new(tr_format!("DTC Details - {}", detail.code))
                .id(egui::Id::unique("openworkshop_inline_dtc_popup"))
                .open(&mut keep_open)
                .default_size(egui::vec2(560.0, 380.0))
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .collapsible(false)
                .show(&ctx, |ui| {
                    render_dtc_detail(ui, &pal, &detail, &mut actions);
                });
            if !keep_open {
                self.inline_dtc_popup = None;
            }
        }

        self.process_actions(actions);
    }
}

fn show_splash_screen(
    ui: &mut Ui,
    pal: &Palette,
    icons: &IconAtlas,
    status: &str,
    error: Option<&str>,
    show_setup: &mut bool,
) -> bool {
    let mut reset_auto = false;
    ui.vertical_centered(|ui| {
        ui.add_space(72.0);
        egui::Frame::new()
            .fill(pal.banner_bg)
            .stroke(Stroke::new(2.0, pal.frame_border))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(36, 28))
            .show(ui, |ui| {
                ui.set_max_width(600.0);
                if let Some(tex) = icons.get(IconId::AppLogo, true) {
                    ui.image((tex.id(), Vec2::splat(96.0)));
                }
                ui.add_space(10.0);
                ui.label(
                    RichText::new("OpenWorkshop")
                        .strong()
                        .size(28.0)
                        .color(Color32::WHITE),
                );
                ui.label(
                    RichText::new(tr!("Cross-Platform Native Rust Workshop Reference"))
                        .size(14.0)
                        .color(pal.banner_fg),
                );
                ui.add_space(16.0);
                if let Some(err) = error {
                    ui.label(
                        RichText::new(err)
                            .color(Color32::from_rgb(255, 175, 168))
                            .size(13.0),
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui
                            .button(tr!("Open F3 Set-up & Choose AutoData Directory..."))
                            .clicked()
                        {
                            *show_setup = true;
                        }
                        if ui.button(tr!("Reset to Auto-Detect")).clicked() {
                            reset_auto = true;
                        }
                    });
                } else {
                    ui.add(egui::Spinner::new().size(24.0).color(pal.banner_fg));
                    ui.add_space(8.0);
                    ui.label(RichText::new(status).color(pal.banner_sub).size(13.5));
                }
            });
    });
    reset_auto
}

fn toolbar_nav_btn(ui: &mut Ui, pal: &Palette, glyph: &str, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
    let bg = if resp.hovered() {
        pal.button_hover_bg
    } else {
        pal.button_bg
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(2), bg);
    p.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0, pal.button_border),
        egui::StrokeKind::Inside,
    );
    p.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(13.0),
        pal.text_primary,
    );
    resp.on_hover_text(tooltip).clicked()
}

fn fkey_button(
    ui: &mut Ui,
    pal: &Palette,
    icons: &IconAtlas,
    icon: IconId,
    fkey: &str,
    tooltip: &str,
    active: bool,
) -> bool {
    let size = Vec2::new(66.0, 50.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if active {
        pal.accordion_open_bg
    } else if resp.hovered() {
        pal.button_hover_bg
    } else {
        pal.button_bg
    };
    let border = if active || resp.hovered() {
        pal.selection_bg
    } else {
        pal.button_border
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(3), bg);
    p.rect_stroke(
        rect,
        CornerRadius::same(3),
        Stroke::new(if active { 1.8 } else { 1.1 }, border),
        egui::StrokeKind::Inside,
    );

    if let Some(tex) = icons.get(icon, true) {
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(rect.center().x, rect.top() + 18.0),
            Vec2::splat(28.0),
        );
        p.image(
            tex.id(),
            icon_rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    p.text(
        egui::pos2(rect.center().x, rect.bottom() - 9.0),
        egui::Align2::CENTER_CENTER,
        fkey,
        FontId::proportional(11.5),
        pal.text_primary,
    );
    resp.on_hover_text(format!("{fkey} - {tooltip}")).clicked()
}
