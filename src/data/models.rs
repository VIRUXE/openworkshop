#![allow(dead_code)]
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone)]
pub struct Manufacturer {
    pub id: String,
    pub name: String,
    pub search: String,
    pub min_yr: Option<i32>,
    pub max_yr: Option<i32>,
    pub year_mask: u128,
    pub model_count: usize,
    pub engine_count: usize,
}

#[derive(Debug, Clone)]
pub struct VehicleModel {
    pub id: String,
    pub parent_id: String,
    pub name: String,
    pub search: String,
    pub min_yr: Option<i32>,
    pub max_yr: Option<i32>,
    pub year_mask: u128,
    pub engine_count: usize,
}

#[derive(Debug, Clone)]
pub struct EngineEntry {
    pub mid: String,
    pub id: String,
    pub parent_id: String,
    pub man_id: String,
    pub man: String,
    pub model: String,
    pub name: String,
    pub ltrs: String,
    pub fuel: String,
    pub ecode: String,
    pub power: String,
    pub tun: String,
    pub st_yr: Option<i32>,
    pub end_yr: Option<i32>,
    pub vehicle_type: String,
    pub search: String,
    pub mid_lower: String,
}

impl EngineEntry {
    pub fn year_span(&self) -> String {
        match (self.st_yr, self.end_yr) {
            (Some(a), Some(b)) if a == b => format!("{a}"),
            (Some(a), Some(b)) => format!("{a}-{:02}", b % 100),
            (Some(a), None) => format!("{a}-"),
            _ => String::new(),
        }
    }

    pub fn matches_year(&self, year: i32) -> bool {
        match (self.st_yr, self.end_yr) {
            (Some(a), Some(b)) => a <= year && year <= b,
            (Some(a), None) => a <= year,
            _ => false,
        }
    }

    /// Engine trim/displacement display without repeating the parent model range prefix.
    pub fn short_engine_name(&self) -> String {
        let trimmed = self.name.trim();
        if !self.model.is_empty() && trimmed.starts_with(&self.model) {
            let rest = trimmed[self.model.len()..].trim();
            if !rest.is_empty() {
                return rest.to_string();
            }
        }
        trimmed.to_string()
    }

    pub fn banner_title(&self) -> String {
        let short_eng = self.short_engine_name();
        let mut parts = vec![self.man.clone(), self.model.clone(), short_eng];
        let yrs = self.year_span();
        if !yrs.is_empty() {
            parts.push(yrs);
        }
        parts
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("  ")
    }

    pub fn fuel_label(&self) -> &str {
        match self.fuel.as_str() {
            "P" | "p" => tr!("Petrol"),
            "D" | "d" => tr!("Diesel"),
            "E" | "e" => tr!("Electric"),
            "H" | "h" => tr!("Hybrid"),
            "G" | "g" => tr!("LPG / Gas"),
            other => other,
        }
    }
}

/// Links parsed on demand from `COMMON/MIDLINKS.IDF` for a single vehicle MID.
#[derive(Debug, Clone, Default)]
pub struct MidLinks {
    pub cats: HashMap<String, Vec<String>>,
    pub timing_drive_hint: Option<String>,
    pub service_ills: Vec<ServiceIllustrationItem>,
    pub type2_gfx: HashMap<String, Vec<DirectGraphicLink>>,
}

impl MidLinks {
    pub fn count(&self, cat: &str) -> usize {
        self.cats.get(cat).map_or(0, Vec::len)
    }

    pub fn sum(&self, cats: &[&str]) -> usize {
        cats.iter().map(|c| self.count(c)).sum()
    }

    pub fn keys(&self, cat: &str) -> &[String] {
        self.cats.get(cat).map_or(&[], Vec::as_slice)
    }
}

#[derive(Debug, Clone, Default)]
pub struct ScriptLabelEntry {
    pub left: String,
    pub right: String,
}

#[derive(Debug, Clone, Default)]
pub struct SgLineEntry {
    pub op_ref: String,
    pub op_text: String,
}

#[derive(Debug, Clone, Default)]
pub struct ScriptTables {
    pub petrol: HashMap<u32, ScriptLabelEntry>,
    pub diesel: HashMap<u32, ScriptLabelEntry>,
    pub wa: HashMap<u32, ScriptLabelEntry>,
    pub rt: HashMap<u32, ScriptLabelEntry>,
    pub rt_code_to_id: HashMap<String, u32>,
    pub sg_lines: HashMap<String, SgLineEntry>,
    pub illhead: HashMap<String, Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct ResolvedFieldLabel {
    pub label: String,
    pub right: String,
    pub group: String,
}

#[derive(Debug, Clone)]
pub struct TdNoteRecord {
    pub chunk_key: String,
    pub note_id: String,
    pub name: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct TdSheetRecord {
    pub key: String,
    pub root: String,
    pub items: BTreeMap<u32, String>,
    pub notes: HashMap<u32, Vec<TdNoteRecord>>,
}

#[derive(Debug, Clone, Default)]
pub struct TpSubmodel {
    pub name: String,
    pub front: String,
    pub rear: String,
    pub laden_front: String,
    pub laden_rear: String,
}

#[derive(Debug, Clone, Default)]
pub struct TpOption {
    pub rim_size: String,
    pub tyre_size: String,
    pub submodels: Vec<TpSubmodel>,
}

#[derive(Debug, Clone, Default)]
pub struct TpRecord {
    pub key: String,
    pub model_desc: String,
    pub year: String,
    pub options: Vec<TpOption>,
}

#[derive(Debug, Clone, Default)]
pub struct ServiceIntervalRow {
    pub seq: String,
    pub kms: String,
    pub miles: String,
    pub months: String,
    pub hours: String,
    pub std_time: String,
    pub at_std_time: String,
    pub add_serv: String,
    pub var_id: String,
    pub disp_str_mths: String,
    pub var_text: Option<String>,
    pub disp_str_text: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ServiceOperation {
    pub line_id: String,
    pub op_ref: String,
    pub op_text: String,
    pub note_ref: Option<String>,
    pub note: Option<String>,
    pub at_add_charge: bool,
}

#[derive(Debug, Clone)]
pub struct ServiceScheduleRecord {
    pub key: String,
    pub services: Vec<ServiceIntervalRow>,
    pub operations: HashMap<String, Vec<ServiceOperation>>,
}

#[derive(Debug, Clone)]
pub struct RtItemRow {
    pub item_id: u32,
    pub label: String,
    pub right: String,
    pub value: String,
    pub hours: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct RtRecord {
    pub key: String,
    pub root: String,
    pub model_hint: String,
    pub items: Vec<RtItemRow>,
}

#[derive(Debug, Clone)]
pub struct DtcSummary {
    pub id: String,
    pub code: String,
    pub title: String,
    pub cause: String,
    pub namespace: String,
}

#[derive(Debug, Clone)]
pub struct DtcMention {
    pub doc: String,
    pub system: String,
    pub manufacturers: Vec<String>,
    pub inferred_man: bool,
    pub mid_count: usize,
    pub sample_mid: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DtcDetail {
    pub code: String,
    pub title: String,
    pub cause: String,
    pub namespace: String,
    pub mentions: Vec<DtcMention>,
}

#[derive(Debug, Clone)]
pub struct ServiceIllustrationItem {
    pub category_code: String,
    pub group: IllustrationGroup,
    pub title: String,
    pub img_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IllustrationGroup {
    DrainRefill,
    SerpentineBelt,
    JackingPoints,
    CabinFilter,
    AcConnectors,
    VehicleIdAndOther,
}

impl IllustrationGroup {
    pub const ALL: &'static [IllustrationGroup] = &[
        IllustrationGroup::DrainRefill,
        IllustrationGroup::SerpentineBelt,
        IllustrationGroup::JackingPoints,
        IllustrationGroup::CabinFilter,
        IllustrationGroup::AcConnectors,
        IllustrationGroup::VehicleIdAndOther,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::DrainRefill => tr!("Drain and refill locations"),
            Self::SerpentineBelt => tr!("Serpentine belt routing"),
            Self::JackingPoints => tr!("Jacking points"),
            Self::CabinFilter => tr!("Cabin filter"),
            Self::AcConnectors => tr!("AC service connectors"),
            Self::VehicleIdAndOther => tr!("VIN / Cyl. head / OBD / Battery"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct DirectGraphicLink {
    pub category_code: String,
    pub title: String,
    pub img_id: String,
}

/// Unified block document view shared across TSB, EM, EMTS, EMGEN, TB,
/// DiagDocs (ABS/AC/SRS/SD/PO/ECL/KP/SI/SL/WD/DIAPRESS), HtmlDocs (BD/EPB/TPMS/GD/WLS/...) & DTCDocs.
#[derive(Debug, Clone)]
pub struct DocView {
    pub key: String,
    pub family: String,
    pub title: String,
    pub subtitle: String,
    pub badges: Vec<String>,
    pub grefs: Vec<String>,
    pub raw: Value,
}

#[derive(Debug, Clone)]
pub struct ParsedSpot {
    pub label: String,
    pub spot_type: u32,
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

#[derive(Debug, Clone)]
pub struct HotspotLegend {
    pub doc: String,
    pub heading: String,
    pub labels: HashMap<String, Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct HotspotBundle {
    pub source_file: String,
    pub width: f32,
    pub height: f32,
    pub spots: Vec<ParsedSpot>,
    pub legends: Vec<HotspotLegend>,
    pub wd_colours: HashMap<String, String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CatalogStats {
    pub manufacturers: usize,
    pub models: usize,
    pub engines: usize,
    pub dtc: usize,
    pub td_sheets: usize,
    pub wa_sheets: usize,
    pub rt_sheets: usize,
    pub timing_procedures: usize,
    pub tsb_bulletins: usize,
    pub graphics_indexed: usize,
    pub sgops_indexed: usize,
    pub sgnotes_loaded: usize,
    pub tdnotes_chunks: usize,
    pub midlinks_indexed: usize,
}

/// F8 Vehicle Type filter categories mapped from `COMMON/MIDS.IDF` `Type` codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum VehicleClass {
    #[default]
    All,
    Cars,
    Vans,
    Trucks,
    Agricultural,
    AltFuel,
}

impl VehicleClass {
    pub const ALL: &'static [VehicleClass] = &[
        VehicleClass::All,
        VehicleClass::Cars,
        VehicleClass::Vans,
        VehicleClass::Trucks,
        VehicleClass::Agricultural,
        VehicleClass::AltFuel,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => tr!("All Vehicles"),
            Self::Cars => tr!("Passenger Cars"),
            Self::Vans => tr!("Light Commercial / Vans"),
            Self::Trucks => tr!("Trucks / HGV & Buses"),
            Self::Agricultural => tr!("Agricultural / Tractors"),
            Self::AltFuel => tr!("Hybrid / Electric / Gas / Flex"),
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::All => tr!("Show every car, van, truck, bus, and tractor in the catalog"),
            Self::Cars => tr!("Petrol, diesel, hybrid, electric, LPG, and flex-fuel passenger cars"),
            Self::Vans => tr!("Light commercial delivery vans and panel vans"),
            Self::Trucks => tr!("Heavy goods vehicles (HGV), trucks, and coaches/buses"),
            Self::Agricultural => tr!("Agricultural machinery and tractors"),
            Self::AltFuel => tr!("Hybrid, battery electric (EV), LPG/CNG bi-fuel, and E85 flex-fuel models"),
        }
    }

    pub fn matches_type(self, vtype: &str) -> bool {
        let t = vtype.trim();
        match self {
            Self::All => true,
            Self::Cars => matches!(t, "1" | "3" | "9" | "11" | "13" | "15" | "18"),
            Self::Vans => matches!(t, "2" | "4" | "14" | "16"),
            Self::Trucks => t == "5",
            Self::Agricultural => t == "70",
            Self::AltFuel => matches!(t, "9" | "11" | "13" | "14" | "15" | "16" | "18"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AbbrevEntry {
    pub code: String,
    pub meaning: String,
}

#[derive(Debug, Clone)]
pub struct WdColourEntry {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct SafetyWarningDoc {
    pub key: String,
    pub title: String,
    pub paragraphs: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct GeneralRefData {
    pub abbreviations: Vec<AbbrevEntry>,
    pub wd_colours: Vec<WdColourEntry>,
    pub wd_colour_note: String,
    pub wd_colour_map: HashMap<String, String>,
    pub safety_warnings: Vec<SafetyWarningDoc>,
}
