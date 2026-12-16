pub mod idf;
pub mod idf_reader;
pub mod models;
pub mod parsers;
pub mod td_groups;

use crate::config::{detect_language_subdir, find_ci_file, read_verinfo};
use idf::IdfStore;
use idf_reader::{build_key_ring, IdfArchive};
use models::*;
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

pub const DTC_FAMILIES: &[&str] = &[
    "P0", "P1", "P2", "P3", "B0", "B1", "B2", "B3", "C0", "C1", "C2", "C3", "U0", "U1", "U2", "U3",
];

#[allow(dead_code)]
pub struct Catalog {
    pub autodata_dir: PathBuf,
    pub verinfo: Option<(String, String)>,
    pub idf: IdfStore,

    pub manufacturers: Vec<Manufacturer>,
    pub mans_by_id: HashMap<String, usize>,
    pub models_by_man: HashMap<String, Vec<VehicleModel>>,
    pub models_by_id: HashMap<String, VehicleModel>,
    pub engines_by_model: HashMap<String, Vec<usize>>,
    pub engines_by_mid: HashMap<String, usize>,
    pub all_engines: Vec<EngineEntry>,
    pub years_desc: Vec<i32>,
    pub year_counts: BTreeMap<i32, usize>,

    pub script: ScriptTables,
    pub sg_phases: BTreeMap<u32, String>,
    pub cdscrstr: HashMap<String, String>,
    pub general_ref: GeneralRefData,

    /// All 6,927+ deduplicated OBD-II / manufacturer DTCs loaded directly from `EOBD2.IDF` + `DTC.IDF`.
    pub dtc_list: Vec<DtcSummary>,
    pub dtc_by_code: HashMap<String, usize>,
    pub dtc_family_counts: HashMap<String, usize>,

    /// Raw doc -> DTC codes found inside `ENG/DTC.IDF`, plus lazily built `doc -> MIDs` map.
    dtc_doc_entries: Vec<(String, String, Vec<String>)>,
    dtc_mentions: Mutex<Option<HashMap<String, Vec<DtcMention>>>>,
    pref_to_man: HashMap<String, String>,

    pub stats: CatalogStats,
}

impl Catalog {
    #[allow(dead_code)]
    pub fn load(autodata_dir: &Path, progress: impl FnMut(&str)) -> Result<Self, String> {
        Self::load_with_key(autodata_dir, None, progress)
    }

    pub fn load_with_key(
        autodata_dir: &Path,
        custom_key: Option<&str>,
        mut progress: impl FnMut(&str),
    ) -> Result<Self, String> {
        let mids_path = find_ci_file(autodata_dir, "COMMON", "MIDS.IDF").ok_or_else(|| {
            tr_format!(
                "COMMON/MIDS.IDF not found under {}. Open F3 Set-up and set the AutoData Directory to your folder containing COMMON/, ENG/, and GRAPHICS/ .IDF files.",
                autodata_dir.display()
            )
        })?;

        let key_ring = build_key_ring(custom_key);
        let lang_sub = detect_language_subdir(autodata_dir);
        let verinfo = read_verinfo(autodata_dir);

        progress(tr!("Opening .IDF container directory tables..."));
        let idf = IdfStore::open_with_key(autodata_dir, custom_key)?;

        progress(tr!("Loading SCRIPT labels, strings, and reference tables..."));
        let script = find_ci_file(autodata_dir, &lang_sub, "SCRIPT.IDF")
            .and_then(|p| IdfArchive::open_with_keys(&p, &key_ring).ok())
            .map(|a| parsers::parse_script_tables(&a))
            .unwrap_or_default();

        let cdscrstr = find_ci_file(autodata_dir, &lang_sub, "CDSCRSTR.IDF")
            .and_then(|p| IdfArchive::open_with_keys(&p, &key_ring).ok())
            .map(|a| parsers::parse_cdscrstr(&a))
            .unwrap_or_default();

        let general_ref = find_ci_file(autodata_dir, &lang_sub, "GENERAL.IDF")
            .and_then(|p| IdfArchive::open_with_keys(&p, &key_ring).ok())
            .map(|a| parsers::parse_general_ref(&a))
            .unwrap_or_default();

        let sg_phases = extract_sg_phases(&script);

        progress(tr!("Decrypting & indexing vehicle tree from COMMON/MIDS.IDF..."));
        let mids_arch = IdfArchive::open_with_keys(&mids_path, &key_ring)?;

        let mut mans_raw: HashMap<String, Manufacturer> = HashMap::new();
        let mut models_raw: HashMap<String, VehicleModel> = HashMap::new();
        let mut all_engines = Vec::with_capacity(mids_arch.len());
        let mut engines_by_model: HashMap<String, Vec<usize>> = HashMap::new();
        let mut engines_by_mid: HashMap<String, usize> = HashMap::with_capacity(mids_arch.len());
        let mut year_counts: BTreeMap<i32, usize> = BTreeMap::new();
        let mut man_model_sets: HashMap<String, HashSet<String>> = HashMap::new();
        let mut pref_counts: HashMap<String, HashMap<String, usize>> = HashMap::new();

        mids_arch.for_each_chunk(|mid_key, payload| {
            let Some(info) = parsers::parse_midinfo(&payload) else {
                return;
            };
            let man_name = clean_text(&info.man);
            if man_name.is_empty() {
                return;
            }
            let mid = mid_key.to_string();
            let man_key = man_name.to_lowercase();
            let man_id = format!("veh:{man_key}");

            mans_raw.entry(man_id.clone()).or_insert_with(|| Manufacturer {
                id: man_id.clone(),
                name: man_name.clone(),
                search: norm_search(&man_name),
                min_yr: None,
                max_yr: None,
                year_mask: 0,
                model_count: 0,
                engine_count: 0,
            });

            let model_name = clean_text(&info.range);
            let parent_id = if !model_name.is_empty() {
                let model_id = format!("veh:{man_key}::{}", model_name.to_lowercase());
                models_raw.entry(model_id.clone()).or_insert_with(|| VehicleModel {
                    id: model_id.clone(),
                    parent_id: man_id.clone(),
                    name: model_name.clone(),
                    search: norm_search(&model_name),
                    min_yr: None,
                    max_yr: None,
                    year_mask: 0,
                    engine_count: 0,
                });
                model_id
            } else {
                man_id.clone()
            };

            let ltrs = clean_text(&info.ltrs);
            let name = match (model_name.is_empty(), ltrs.is_empty()) {
                (false, false) => format!("{model_name} {ltrs}"),
                (false, true) => model_name.clone(),
                (true, false) => ltrs.clone(),
                (true, true) => mid.clone(),
            };

            if mid.len() >= 3 {
                *pref_counts
                    .entry(mid[..3].to_uppercase())
                    .or_default()
                    .entry(man_name.clone())
                    .or_insert(0) += 1;
            }

            let st_yr = parse_year(&info.st_yr);
            let mut end_yr = parse_year(&info.end_yr);
            if let (Some(s), Some(e)) = (st_yr, end_yr) {
                if e < s {
                    end_yr = Some(s);
                }
            }

            let mut yr_mask: u128 = 0;
            if let (Some(s), Some(e)) = (st_yr, end_yr) {
                for y in s..=e {
                    if (1900..2028).contains(&y) {
                        yr_mask |= 1u128 << (y - 1900);
                        *year_counts.entry(y).or_insert(0) += 1;
                    }
                }
            }

            if let Some(m) = models_raw.get_mut(&parent_id) {
                m.engine_count += 1;
                m.year_mask |= yr_mask;
                if let Some(s) = st_yr {
                    m.min_yr = Some(m.min_yr.map_or(s, |cur| cur.min(s)));
                }
                if let Some(e) = end_yr {
                    m.max_yr = Some(m.max_yr.map_or(e, |cur| cur.max(e)));
                }
            }
            if let Some(man) = mans_raw.get_mut(&man_id) {
                man.engine_count += 1;
                man.year_mask |= yr_mask;
                if parent_id != man_id {
                    man_model_sets
                        .entry(man_id.clone())
                        .or_default()
                        .insert(parent_id.clone());
                }
                if let Some(s) = st_yr {
                    man.min_yr = Some(man.min_yr.map_or(s, |cur| cur.min(s)));
                }
                if let Some(e) = end_yr {
                    man.max_yr = Some(man.max_yr.map_or(e, |cur| cur.max(e)));
                }
            }

            let fuel = info.fuel.trim().to_string();
            let ecode = info.ecode.trim().to_string();
            let power = clean_text(&info.power);
            let tun = info.tun.trim().to_string();
            let vehicle_type = info.vehicle_type.trim().to_string();

            let search = norm_search(&format!(
                "{man_name} {model_name} {name} {ecode} {ltrs} {tun} {mid}"
            ));
            let mid_lower = mid.to_lowercase();

            let idx = all_engines.len();
            engines_by_mid.insert(mid.to_uppercase(), idx);
            engines_by_model.entry(parent_id.clone()).or_default().push(idx);
            all_engines.push(EngineEntry {
                id: format!("veh:{mid}"),
                mid,
                parent_id,
                man_id,
                man: man_name,
                model: model_name,
                name,
                ltrs,
                fuel,
                ecode,
                power,
                tun,
                st_yr,
                end_yr,
                vehicle_type,
                search,
                mid_lower,
            });
        })?;

        for indices in engines_by_model.values_mut() {
            indices.sort_by(|&a, &b| {
                let ea = &all_engines[a];
                let eb = &all_engines[b];
                ea.name
                    .to_lowercase()
                    .cmp(&eb.name.to_lowercase())
                    .then(ea.st_yr.unwrap_or(0).cmp(&eb.st_yr.unwrap_or(0)))
                    .then(ea.mid.cmp(&eb.mid))
            });
        }

        let mut models_by_man: HashMap<String, Vec<VehicleModel>> = HashMap::new();
        for model in models_raw.values() {
            models_by_man
                .entry(model.parent_id.clone())
                .or_default()
                .push(model.clone());
        }
        for list in models_by_man.values_mut() {
            list.sort_by(|a, b| {
                a.name
                    .to_lowercase()
                    .cmp(&b.name.to_lowercase())
                    .then(a.min_yr.unwrap_or(0).cmp(&b.min_yr.unwrap_or(0)))
            });
        }

        for (man_id, set) in man_model_sets {
            if let Some(m) = mans_raw.get_mut(&man_id) {
                m.model_count = set.len();
            }
        }

        let mut manufacturers: Vec<Manufacturer> = mans_raw.into_values().collect();
        manufacturers.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let mans_by_id: HashMap<String, usize> = manufacturers
            .iter()
            .enumerate()
            .map(|(i, m)| (m.id.clone(), i))
            .collect();

        let mut years_desc: Vec<i32> = year_counts.keys().copied().collect();
        years_desc.sort_by(|a, b| b.cmp(a));

        let pref_to_man: HashMap<String, String> = pref_counts
            .into_iter()
            .filter_map(|(pref, counts)| {
                counts
                    .into_iter()
                    .min_by_key(|(name, cnt)| (name.len(), std::cmp::Reverse(*cnt)))
                    .map(|(name, _)| (pref, name))
            })
            .collect();

        progress(tr!("Indexing Diagnostic Trouble Codes from ENG/EOBD2.IDF & ENG/DTC.IDF..."));
        let mut dtc_map: HashMap<String, DtcSummary> = HashMap::with_capacity(8_000);
        if let Some(ref eobd2) = idf.eobd2 {
            let _ = eobd2.for_each_chunk(|_, payload| {
                for row in parsers::parse_eobd2_chunk(&payload) {
                    dtc_map.entry(row.code.clone()).or_insert(row);
                }
            });
        }

        static INLINE_DTC_RE: OnceLock<Regex> = OnceLock::new();
        let inline_dtc_re = INLINE_DTC_RE.get_or_init(|| {
            Regex::new(r"(?:^|[^A-Za-z])([PCBU][0-3][0-9A-F]{3}(?:-[0-9A-F]{2})?)").unwrap()
        });
        let mut dtc_doc_entries: Vec<(String, String, Vec<String>)> = Vec::new();

        if let Some(ref dtc_arch) = idf.dtc {
            let _ = dtc_arch.for_each_chunk(|doc_key, payload| {
                if let Some((doc, rows)) = parsers::parse_dtc_chunk(doc_key, &payload) {
                    for row in rows {
                        dtc_map.entry(row.code.clone()).or_insert(row);
                    }
                    let mut found: HashSet<String> = HashSet::new();
                    if let Some(blocks) = doc.raw.get("blocks").and_then(Value::as_array) {
                        for blk in blocks {
                            if let Some(cells) = blk.get("cells").and_then(Value::as_array) {
                                for c in cells.iter().filter_map(Value::as_str) {
                                    for cap in inline_dtc_re.captures_iter(c) {
                                        found.insert(cap[1].to_uppercase());
                                    }
                                }
                            } else if let Some(txt) = blk.get("text").and_then(Value::as_str) {
                                for cap in inline_dtc_re.captures_iter(txt) {
                                    found.insert(cap[1].to_uppercase());
                                }
                            }
                        }
                    }
                    if !found.is_empty() {
                        dtc_doc_entries.push((
                            doc_key.to_string(),
                            doc.subtitle,
                            found.into_iter().collect(),
                        ));
                    }
                }
            });
        }

        let mut dtc_list: Vec<DtcSummary> = dtc_map.into_values().collect();
        dtc_list.sort_by(|a, b| a.code.cmp(&b.code));
        let mut dtc_family_counts: HashMap<String, usize> = DTC_FAMILIES
            .iter()
            .map(|f| ((*f).to_string(), 0usize))
            .collect();
        let mut dtc_by_code = HashMap::with_capacity(dtc_list.len());
        for (i, d) in dtc_list.iter().enumerate() {
            dtc_by_code.insert(d.code.clone(), i);
            if d.code.len() >= 2 {
                if let Some(c) = dtc_family_counts.get_mut(&d.code[..2]) {
                    *c += 1;
                }
            }
        }

        let stats = CatalogStats {
            manufacturers: manufacturers.len(),
            models: models_raw.len(),
            engines: all_engines.len(),
            dtc: dtc_list.len(),
            td_sheets: idf.td.as_ref().map_or(0, IdfArchive::len),
            wa_sheets: idf.wa.as_ref().map_or(0, IdfArchive::len),
            rt_sheets: idf.rt.as_ref().map_or(0, IdfArchive::len),
            timing_procedures: idf.tb.as_ref().map_or(0, IdfArchive::len),
            tsb_bulletins: idf.tsb.as_ref().map_or(0, IdfArchive::len),
            graphics_indexed: idf.img_index.len(),
            sgops_indexed: idf.sgops.as_ref().map_or(0, IdfArchive::len),
            sgnotes_loaded: idf.sgnotes.len(),
            tdnotes_chunks: idf.tdnotes.as_ref().map_or(0, IdfArchive::len),
            midlinks_indexed: idf.midlinks.len(),
        };

        Ok(Self {
            autodata_dir: autodata_dir.to_path_buf(),
            verinfo,
            idf,
            manufacturers,
            mans_by_id,
            models_by_man,
            models_by_id: models_raw,
            engines_by_model,
            engines_by_mid,
            all_engines,
            years_desc,
            year_counts,
            script,
            sg_phases,
            cdscrstr,
            general_ref,
            dtc_list,
            dtc_by_code,
            dtc_family_counts,
            dtc_doc_entries,
            dtc_mentions: Mutex::new(None),
            pref_to_man,
            stats,
        })
    }

    pub fn engine(&self, mid: &str) -> Option<&EngineEntry> {
        self.engines_by_mid
            .get(&mid.to_uppercase())
            .map(|&i| &self.all_engines[i])
    }

    pub fn manufacturers_for_filter(
        &self,
        year: Option<i32>,
        vclass: VehicleClass,
    ) -> Vec<&Manufacturer> {
        if vclass == VehicleClass::All {
            return match year {
                None => self.manufacturers.iter().collect(),
                Some(y) if (1900..2028).contains(&y) => {
                    let bit = 1u128 << (y - 1900);
                    self.manufacturers
                        .iter()
                        .filter(|m| (m.year_mask & bit) != 0)
                        .collect()
                }
                _ => Vec::new(),
            };
        }
        let mut active_mans: HashSet<&str> = HashSet::new();
        for e in &self.all_engines {
            if vclass.matches_type(&e.vehicle_type) && year.map_or(true, |y| e.matches_year(y)) {
                active_mans.insert(e.man_id.as_str());
            }
        }
        self.manufacturers
            .iter()
            .filter(|m| active_mans.contains(m.id.as_str()))
            .collect()
    }

    pub fn models_for_filter(
        &self,
        man_id: &str,
        year: Option<i32>,
        vclass: VehicleClass,
    ) -> Vec<&VehicleModel> {
        let Some(mods) = self.models_by_man.get(man_id) else {
            return Vec::new();
        };
        if vclass == VehicleClass::All {
            return match year {
                None => mods.iter().collect(),
                Some(y) if (1900..2028).contains(&y) => {
                    let bit = 1u128 << (y - 1900);
                    mods.iter().filter(|m| (m.year_mask & bit) != 0).collect()
                }
                _ => Vec::new(),
            };
        }
        mods.iter()
            .filter(|m| {
                self.engines_by_model.get(&m.id).is_some_and(|indices| {
                    indices.iter().any(|&i| {
                        let e = &self.all_engines[i];
                        vclass.matches_type(&e.vehicle_type)
                            && year.map_or(true, |y| e.matches_year(y))
                    })
                })
            })
            .collect()
    }

    pub fn engines_for_filter(
        &self,
        model_id: &str,
        year: Option<i32>,
        vclass: VehicleClass,
    ) -> Vec<&EngineEntry> {
        let Some(indices) = self.engines_by_model.get(model_id) else {
            return Vec::new();
        };
        indices
            .iter()
            .map(|&i| &self.all_engines[i])
            .filter(|e| {
                vclass.matches_type(&e.vehicle_type) && year.map_or(true, |y| e.matches_year(y))
            })
            .collect()
    }

    pub fn count_for_vehicle_class(&self, vclass: VehicleClass) -> usize {
        if vclass == VehicleClass::All {
            return self.all_engines.len();
        }
        self.all_engines
            .iter()
            .filter(|e| vclass.matches_type(&e.vehicle_type))
            .count()
    }

    pub fn search_engines(&self, query: &str, year: Option<i32>, limit: usize) -> Vec<&EngineEntry> {
        let qn = norm_search(query);
        if qn.is_empty() {
            return Vec::new();
        }
        let tokens: Vec<&str> = qn.split_whitespace().collect();
        let compact = qn.replace(' ', "");

        let mut scored: Vec<(i32, usize)> = Vec::new();
        for (idx, e) in self.all_engines.iter().enumerate() {
            if let Some(y) = year {
                if !e.matches_year(y) {
                    continue;
                }
            }
            if e.mid_lower == compact {
                scored.push((1000, idx));
                continue;
            }
            if compact.len() >= 2 && e.mid_lower.starts_with(&compact) {
                scored.push((850, idx));
                continue;
            }
            if tokens.iter().all(|t| e.search.contains(t)) {
                let mut s = 200;
                if e.ecode.to_lowercase() == compact {
                    s += 350;
                } else if e.ecode.to_lowercase().starts_with(&compact) {
                    s += 150;
                }
                if e.man.to_lowercase().starts_with(tokens[0]) {
                    s += 40;
                }
                if e.model.to_lowercase().starts_with(tokens[0]) {
                    s += 40;
                }
                scored.push((s, idx));
            }
        }
        scored.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| self.all_engines[a.1].man.cmp(&self.all_engines[b.1].man))
                .then_with(|| self.all_engines[a.1].model.cmp(&self.all_engines[b.1].model))
        });
        scored
            .into_iter()
            .take(limit)
            .map(|(_, i)| &self.all_engines[i])
            .collect()
    }

    /// Official `ENG/SCRIPT.IDF` field labels joined with built-in section groups.
    pub fn labels_for_root(&self, root: &str) -> (HashMap<u32, ResolvedFieldLabel>, Vec<String>) {
        let official_map = match root.to_uppercase().as_str() {
            "DIESELDATA" => &self.script.diesel,
            "WAMDATA" => &self.script.wa,
            _ => &self.script.petrol,
        };
        let mut out = HashMap::with_capacity(official_map.len());
        for (&iid, entry) in official_map {
            let left = entry.left.trim();
            let right = entry.right.trim();
            let label = if !left.is_empty() {
                left.to_string()
            } else if !right.is_empty() {
                right.to_string()
            } else {
                continue;
            };
            let qualifier = if !left.is_empty() && !right.is_empty() {
                right.to_string()
            } else {
                String::new()
            };
            out.insert(
                iid,
                ResolvedFieldLabel {
                    label,
                    right: qualifier,
                    group: td_groups::group_for_item(root, iid).to_string(),
                },
            );
        }
        let order = td_groups::group_order_for_root(root)
            .iter()
            .map(|&s| s.to_string())
            .collect();
        (out, order)
    }

    pub fn load_td_or_wa(&self, is_wa: bool, key: &str, mid: &str) -> Option<TdSheetRecord> {
        let arch = if is_wa {
            self.idf.wa.as_ref()?
        } else {
            self.idf.td.as_ref()?
        };
        let raw = arch.read_chunk(key)?;
        let (root, items, note_refs) = parsers::parse_adb_sheet(&raw)?;

        let mut notes: HashMap<u32, Vec<TdNoteRecord>> = HashMap::new();
        if !is_wa {
            for (iid, refs) in note_refs {
                for r in refs {
                    if let Some(note) = self.idf.lookup_tdnote(&root, mid, &r) {
                        notes.entry(iid).or_default().push(note);
                    }
                }
            }
        }
        Some(TdSheetRecord {
            key: key.to_string(),
            root,
            items,
            notes,
        })
    }

    pub fn load_tp(&self, key: &str) -> Option<TpRecord> {
        let raw = self.idf.tp.as_ref()?.read_chunk(key)?;
        parsers::parse_tp(key, &raw)
    }

    pub fn load_service_schedule(&self, key: &str) -> Option<ServiceScheduleRecord> {
        let raw = self.idf.sgint.as_ref()?.read_chunk(key)?;
        let services = parsers::parse_sgint(&raw, &self.cdscrstr);
        let operations = self.idf.read_sgops(key, &self.script.sg_lines);
        Some(ServiceScheduleRecord {
            key: key.to_string(),
            services,
            operations,
        })
    }

    pub fn load_rt(&self, is_incjob: bool, key: &str) -> Option<RtRecord> {
        let arch = if is_incjob {
            self.idf.rtincjob.as_ref()?
        } else {
            self.idf.rt.as_ref()?
        };
        let raw = arch.read_chunk(key)?;
        parsers::parse_rt(key, &raw, &self.script)
    }

    pub fn load_tb(&self, key: &str) -> Option<(Value, DocView)> {
        let raw = self.idf.tb.as_ref()?.read_chunk(key)?;
        parsers::parse_tb_doc_and_procedure(key, &raw)
    }

    pub fn load_doc(&self, family: &str, key: &str) -> Option<DocView> {
        let fam_u = family.to_uppercase();
        let arch = self.idf.archive_for_family(&fam_u)?;
        let raw = arch.read_chunk(key)?;
        match fam_u.as_str() {
            "TSB" | "TSBDOC" => parsers::parse_tsb_doc(key, &raw),
            "TB" => parsers::parse_tb_doc_and_procedure(key, &raw).map(|(_, d)| d),
            "DTC" | "DTCDOCS" => parsers::parse_dtc_chunk(key, &raw).map(|(d, _)| d),
            "BD" | "EPB" | "GUIDEDDIAG" | "SGSUM" | "TPMS" | "WANOTES" | "WDCDHLP" | "WLS" => {
                parsers::parse_html_doc(&fam_u, key, &raw)
            }
            _ => parsers::parse_diag_or_em_doc(&fam_u, key, &raw),
        }
    }

    /// Load embedded BMP hotspots + on-demand document callout legends + `WDCOLHOT` wire colours.
    pub fn load_hotspots_for(
        &self,
        img_id: &str,
        doc_hint: Option<&str>,
        vehicle_links: Option<&MidLinks>,
    ) -> Option<HotspotBundle> {
        let (source_file, width, height, spots) = self.idf.read_graphic_hotspots(img_id)?;
        let spot_codes: HashSet<String> = spots.iter().map(|s| s.label.clone()).collect();
        let legends = self
            .idf
            .extract_legends_for_img(img_id, doc_hint, vehicle_links, &spot_codes);
        if spots.is_empty() && legends.is_empty() {
            return None;
        }
        Some(HotspotBundle {
            source_file,
            width,
            height,
            spots,
            legends,
            wd_colours: self.general_ref.wd_colour_map.clone(),
        })
    }

    pub fn search_dtc(&self, q: &str, family: &str, limit: usize) -> (usize, Vec<DtcSummary>) {
        let fam_u = family.trim().to_uppercase();
        let q_low = q.trim().to_lowercase();
        let mut total = 0usize;
        let mut items = Vec::new();
        for d in &self.dtc_list {
            if !fam_u.is_empty() && !d.code.starts_with(&fam_u) {
                continue;
            }
            if !q_low.is_empty()
                && !d.code.to_lowercase().contains(&q_low)
                && !d.title.to_lowercase().contains(&q_low)
                && !d.cause.to_lowercase().contains(&q_low)
            {
                continue;
            }
            total += 1;
            if items.len() < limit {
                items.push(d.clone());
            }
        }
        (total, items)
    }

    pub fn dtc_detail(&self, code: &str) -> Option<DtcDetail> {
        let code_u = code.trim().to_uppercase();
        let &idx = self.dtc_by_code.get(&code_u)?;
        let summary = &self.dtc_list[idx];
        let mentions = self.dtc_mentions_for(&code_u);
        Some(DtcDetail {
            code: summary.code.clone(),
            title: summary.title.clone(),
            cause: summary.cause.clone(),
            namespace: summary.namespace.clone(),
            mentions,
        })
    }

    fn dtc_mentions_for(&self, code_u: &str) -> Vec<DtcMention> {
        let mut guard = self.dtc_mentions.lock().unwrap();
        if guard.is_none() {
            // Scan MIDLINKS.IDF once on first DTC detail lookup to bind DTC docs -> vehicles.
            let mut doc_to_mids: HashMap<String, Vec<String>> = HashMap::new();
            let _ = self.idf.midlinks.for_each_chunk(|mid, payload| {
                let text = idf_reader::decode_cp1252(&payload);
                if !text.contains("DTC") {
                    return;
                }
                let links = parsers::parse_midlinks_chunk(
                    &payload,
                    &self.idf.gd_menus,
                    |_| false,
                    |_| false,
                    |_| false,
                );
                for doc in links.keys("dtcdocs") {
                    doc_to_mids.entry(doc.to_uppercase()).or_default().push(mid.to_string());
                }
            });

            let mut mentions: HashMap<String, Vec<DtcMention>> = HashMap::new();
            for (doc_key, system, codes) in &self.dtc_doc_entries {
                let mids = doc_to_mids.get(&doc_key.to_uppercase());
                let mut mans_set: HashSet<String> = HashSet::new();
                if let Some(mlist) = mids {
                    for m in mlist {
                        if let Some(e) = self.engine(m) {
                            if !e.man.is_empty() {
                                mans_set.insert(e.man.clone());
                            }
                        }
                    }
                }
                let mut mans: Vec<String> = mans_set.into_iter().collect();
                mans.sort();
                let mut inferred_man = false;
                if mans.is_empty() && doc_key.len() >= 3 {
                    if let Some(fb) = self.pref_to_man.get(&doc_key[..3].to_uppercase()) {
                        mans.push(fb.clone());
                        inferred_man = true;
                    }
                }
                let entry = DtcMention {
                    doc: doc_key.clone(),
                    system: system.clone(),
                    manufacturers: mans,
                    inferred_man,
                    mid_count: mids.map_or(0, Vec::len),
                    sample_mid: mids.and_then(|v| v.first().cloned()),
                };
                for c in codes {
                    if self.dtc_by_code.contains_key(c) {
                        mentions.entry(c.clone()).or_default().push(entry.clone());
                    }
                }
            }
            for list in mentions.values_mut() {
                list.sort_by(|a, b| {
                    a.manufacturers
                        .join(",")
                        .cmp(&b.manufacturers.join(","))
                        .then(a.doc.cmp(&b.doc))
                });
            }
            *guard = Some(mentions);
        }
        guard
            .as_ref()
            .and_then(|m| m.get(code_u))
            .cloned()
            .unwrap_or_default()
    }
}

fn extract_sg_phases(script: &ScriptTables) -> BTreeMap<u32, String> {
    let mut phases = BTreeMap::new();
    for info in script.sg_lines.values() {
        let r = info.op_ref.trim();
        let t = info.op_text.trim();
        if let Ok(num) = r.parse::<u32>() {
            if !t.is_empty() {
                phases.insert(num, t.to_string());
            }
        }
    }
    phases
}

pub fn clean_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_ws = false;
    for ch in s.trim().chars() {
        if ch == ' ' || ch == '\t' {
            if !prev_ws {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    out
}

pub fn norm_search(s: &str) -> String {
    clean_text(&s.to_lowercase().replace(',', "."))
}

fn parse_year(s: &str) -> Option<i32> {
    let t = s.trim();
    if t.len() == 4 && t.chars().all(|c| c.is_ascii_digit()) {
        t.parse().ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::IconId;

    fn raw_adcda2_dir() -> PathBuf {
        if let Ok(env_dir) = std::env::var("AUTODATA_DIR") {
            if !env_dir.trim().is_empty() {
                return PathBuf::from(env_dir);
            }
        }
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("autodata")
            .join("ADCDA2")
    }

    fn write_plaintext_idf(path: &Path, width: usize, entries: &[(&str, &[u8])]) {
        let stride = width + 8;
        let header_size = stride * (entries.len() + 1);
        let mut out = vec![0u8; header_size];
        out[0..2].copy_from_slice(b"ID");
        out[2..6].copy_from_slice(&(width as u32).to_le_bytes());
        out[6..10].copy_from_slice(&(entries.len() as u32).to_le_bytes());

        let mut cursor = header_size as u32;
        for (i, (key, payload)) in entries.iter().enumerate() {
            let slot = (i + 1) * stride;
            let kb = key.as_bytes();
            let klen = kb.len().min(width - 1);
            out[slot] = klen as u8;
            out[slot + 1..slot + 1 + klen].copy_from_slice(&kb[..klen]);
            let body_len = (payload.len() + 10) as u32;
            out[slot + width..slot + width + 4].copy_from_slice(&cursor.to_le_bytes());
            out[slot + width + 4..slot + width + 8].copy_from_slice(&body_len.to_le_bytes());
            cursor += body_len;
        }
        for (_, payload) in entries {
            out.extend_from_slice(b"NC");
            let plen = payload.len() as u32;
            out.extend_from_slice(&plen.to_le_bytes());
            out.extend_from_slice(&plen.to_le_bytes());
            out.extend_from_slice(payload);
        }
        if let Some(p) = path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        std::fs::write(path, out).expect("write synthetic IDF");
    }

    #[test]
    fn all_33_embedded_icons_decode_cleanly() {
        assert_eq!(IconId::ALL.len(), 33);
        for &id in IconId::ALL {
            let img = image::load_from_memory(id.bytes())
                .unwrap_or_else(|e| panic!("Icon {} failed to decode: {e}", id.name()));
            assert_eq!(img.width(), 128, "icon {} width", id.name());
            assert_eq!(img.height(), 128, "icon {} height", id.name());
        }
    }

    #[test]
    fn synthetic_idf_catalog_and_hotspot_pipeline() {
        let tmp = std::env::temp_dir().join(format!(
            "openworkshop_synth_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);

        write_plaintext_idf(
            &tmp.join("COMMON").join("MIDS.IDF"),
            10,
            &[(
                "EXM00001",
                br#"<MIDInfo><Man>Example Motors</Man><Range>Roadster</Range><ltrs>2,0</ltrs><fuel>P</fuel><ECode>EX20A</ECode><Power>110 (150) 6000</Power><Tun>Cat</Tun><StYr>2012</StYr><EndYr>2014</EndYr><Type>1</Type></MIDInfo>"#,
            )],
        );
        write_plaintext_idf(
            &tmp.join("COMMON").join("MIDLINKS.IDF"),
            10,
            &[(
                "EXM00001",
                br#"<MID ID="EXM00001"><Category ID="TD" Type="3"><Link>1</Link></Category><Category ID="SB" Type="2"><Link>90001</Link></Category></MID>"#,
            )],
        );
        write_plaintext_idf(
            &tmp.join("COMMON").join("TD.IDF"),
            10,
            &[(
                "00001",
                br#"<PETROLDATA><ADB ID="1"><ITEM ID="7">EX20A</ITEM><ITEM ID="211">45 Nm <NoteRef>1</NoteRef></ITEM></ADB></PETROLDATA>"#,
            )],
        );
        write_plaintext_idf(
            &tmp.join("ENG").join("SCRIPT.IDF"),
            10,
            &[(
                "PET",
                br#"<PETROLTEXT><ITEM ID="7"><TEXTLEFT>Engine</TEXTLEFT><TEXTRIGHT>Code</TEXTRIGHT></ITEM><ITEM ID="211"><TEXTLEFT>Cylinder head</TEXTLEFT><TEXTRIGHT>Nm</TEXTRIGHT></ITEM></PETROLTEXT>"#,
            )],
        );
        write_plaintext_idf(
            &tmp.join("ENG").join("TDNOTES.IDF"),
            14,
            &[(
                "PETNOTESEXM",
                br#"<AllNotes><txtno ID="1" name="Bolt Note"><txtx1>Always renew bolts.</txtx1></txtno></AllNotes>"#,
            )],
        );
        write_plaintext_idf(
            &tmp.join("ENG").join("EOBD2.IDF"),
            10,
            &[(
                "EOBD2",
                br#"<MiscDoc><maintext><tf3d1>P0420<T/>Catalyst system efficiency below threshold<T/>Catalytic converter</tf3d1></maintext></MiscDoc>"#,
            )],
        );

        // Minimal 1x1 24-bit BMP (58 bytes) + one 31-byte embedded hotspot trailer
        let mut bmp_with_spot = vec![0u8; 58];
        bmp_with_spot[0..2].copy_from_slice(b"BM");
        bmp_with_spot[2..6].copy_from_slice(&58u32.to_le_bytes());
        bmp_with_spot[10..14].copy_from_slice(&54u32.to_le_bytes());
        bmp_with_spot[14..18].copy_from_slice(&40u32.to_le_bytes());
        bmp_with_spot[18..22].copy_from_slice(&100i32.to_le_bytes());
        bmp_with_spot[22..26].copy_from_slice(&100i32.to_le_bytes());
        bmp_with_spot[26..28].copy_from_slice(&1u16.to_le_bytes());
        bmp_with_spot[28..30].copy_from_slice(&24u16.to_le_bytes());
        let mut spot = [0u8; 31];
        spot[0] = 2;
        spot[1..3].copy_from_slice(b"A1");
        spot[11..15].copy_from_slice(&1u32.to_le_bytes());
        spot[15..19].copy_from_slice(&10i32.to_le_bytes());
        spot[19..23].copy_from_slice(&12i32.to_le_bytes());
        spot[23..27].copy_from_slice(&40i32.to_le_bytes());
        spot[27..31].copy_from_slice(&42i32.to_le_bytes());
        bmp_with_spot.extend_from_slice(&spot);

        write_plaintext_idf(
            &tmp.join("GRAPHICS").join("SB.IDF"),
            10,
            &[("90001", &bmp_with_spot)],
        );

        let cat = Catalog::load(&tmp, |_| {}).expect("synthetic IDF catalog loads");
        assert_eq!(cat.stats.manufacturers, 1);
        assert_eq!(cat.stats.engines, 1);
        assert_eq!(cat.stats.dtc, 1);
        let td = cat
            .load_td_or_wa(false, "00001", "EXM00001")
            .expect("synthetic TD loads");
        assert_eq!(td.items.get(&7).map(String::as_str), Some("EX20A"));
        assert_eq!(td.notes.get(&211).unwrap()[0].lines[0], "Always renew bolts.");
        let hs = cat
            .load_hotspots_for("90001", None, None)
            .expect("synthetic BMP hotspot trailer parses");
        assert_eq!(hs.spots.len(), 1);
        assert_eq!(hs.spots[0].label, "A1");

        // Verify FIPS 180-4 SHA-1 helper, hex/passphrase parsing, and clear VERINFO error reporting
        let abc_sha1 = idf_reader::sha1_digest(b"abc");
        assert_eq!(
            abc_sha1,
            [
                0xa9, 0x99, 0x3e, 0x36, 0x47, 0x06, 0x81, 0x6a, 0xba, 0x3e, 0x25, 0x71, 0x78,
                0x50, 0xc2, 0x6c, 0x9c, 0xd0, 0xd8, 0x9d,
            ]
        );
        assert_eq!(
            idf_reader::parse_archive_key("a9993e364706816aba3e25717850c26c9cd0d89d"),
            Some(abc_sha1)
        );
        assert_eq!(idf_reader::parse_archive_key("abc"), Some(abc_sha1));

        // Corrupt MIDLINKS.IDF + add VERINFO.DAT to confirm actionable version error
        std::fs::write(
            tmp.join("COMMON").join("VERINFO.DAT"),
            "[PRODUCT INFORMATION]\r\nProductCode=CDA3.38\r\nVersionNo=8.500\r\n",
        )
        .unwrap();
        std::fs::write(tmp.join("COMMON").join("MIDLINKS.IDF"), [0xAAu8; 64]).unwrap();
        let err = Catalog::load(&tmp, |_| {}).err().expect("bad key should error cleanly");
        assert!(err.contains("CDA3.38"), "expected VERINFO product in error: {err}");
        assert!(err.contains("8.500"), "expected VERINFO version in error: {err}");

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    #[ignore = "requires local AUTODATA_DIR .IDF archive"]
    fn direct_raw_idf_end_to_end_verification() {
        let dir = raw_adcda2_dir();
        assert!(
            dir.join("COMMON").join("MIDS.IDF").is_file(),
            "Expected raw encrypted IDF directory at {}",
            dir.display()
        );
        let cat = Catalog::load(&dir, |_| {}).expect("Catalog::load straight from raw .IDF should succeed");

        // 3.41 PT-PT (CDA3.38) ships an older, smaller dataset with different
        // MID keys: verify the load invariants only, not the 3.45 spot checks.
        let verinfo = std::fs::read_to_string(dir.join("COMMON").join("VERINFO.DAT"))
            .unwrap_or_default();
        if verinfo.contains("CDA3.38") {
            assert!(cat.stats.manufacturers > 0, "3.41 manufacturers: {}", cat.stats.manufacturers);
            assert!(cat.stats.models > 0, "3.41 models: {}", cat.stats.models);
            assert!(cat.stats.midlinks_indexed > 0, "3.41 midlinks: {}", cat.stats.midlinks_indexed);
            assert!(cat.stats.graphics_indexed > 0, "3.41 graphics: {}", cat.stats.graphics_indexed);
            return;
        }

        assert_eq!(cat.stats.manufacturers, 125);
        assert!(cat.stats.models >= 2496, "models: {}", cat.stats.models);
        assert_eq!(cat.stats.engines, 21570);
        assert!(cat.stats.dtc >= 6927, "dtc: {}", cat.stats.dtc);
        assert!(
            cat.stats.graphics_indexed > 60_000,
            "graphics indexed: {}",
            cat.stats.graphics_indexed
        );
        assert_eq!(cat.stats.sgops_indexed, 19657);
        assert_eq!(cat.stats.sgnotes_loaded, 1879);
        assert_eq!(cat.stats.midlinks_indexed, 21570);

        // 1. ALF00001 -> TD 00001 + official SCRIPT labels + WA 04450
        let alf = cat.engine("ALF00001").expect("ALF00001 exists");
        assert_eq!(alf.man, "Alfa Romeo");
        let alf_links = cat.idf.read_mid_links("ALF00001");
        assert!(alf_links.keys("td").iter().any(|k| k == "00001"));
        let td = cat
            .load_td_or_wa(false, "00001", "ALF00001")
            .expect("TD 00001 decrypts & parses");
        assert!(td.items.len() >= 90);
        let (labels, group_order) = cat.labels_for_root(&td.root);
        assert!(labels.len() >= 300);
        assert!(!group_order.is_empty());

        // 2. ROV07462 -> TD 00263 item 211 resolves ENG/TDNOTES.IDF PETNOTESROV#18
        let rov_td = cat
            .load_td_or_wa(false, "00263", "ROV07462")
            .expect("TD 00263 loads");
        let notes_211 = rov_td
            .notes
            .get(&211)
            .expect("TD 00263 item 211 resolves TDNOTES on demand");
        assert!(!notes_211.is_empty());
        assert_eq!(notes_211[0].note_id, "18");

        // 3. CAD17242 -> MIDLINKS Type=2 Service Illustrations + direct BMP decrypt & decode
        let cad_links = cat.idf.read_mid_links("CAD17242");
        assert!(cad_links
            .service_ills
            .iter()
            .any(|i| i.img_id == "106772" && i.category_code == "SB"));
        assert!(cad_links.service_ills.iter().any(|i| i.category_code == "PF"));
        assert!(cad_links.service_ills.iter().any(|i| i.category_code == "JP"));
        assert!(cad_links.service_ills.iter().any(|i| i.category_code == "GF"));
        let bmp = cat.idf.read_image("106772").expect("BMP 106772 decrypts");
        let decoded = image::load_from_memory(&bmp).expect("BMP 106772 decodes");
        assert!(decoded.width() > 100 && decoded.height() > 100);
        assert!(!cad_links.type2_gfx.is_empty());

        // 4. Service schedule live SGINT + SGOPS + SGNOTES + CDSCRSTR straight from .IDF
        let sg = cat
            .load_service_schedule("AUDSG9900001")
            .expect("AUDSG9900001 loads");
        assert!(!sg.services.is_empty());
        assert!(!sg.operations.is_empty());
        assert!(sg.services.iter().any(|s| s.disp_str_text.is_some()));

        // 5. MIN13551 -> TSB docs from ENG/TSB.IDF
        let mini_links = cat.idf.read_mid_links("MIN13551");
        assert!(mini_links.count("tsb") >= 40);
        let tsb_doc = cat.load_doc("TSB", "MIN10FIX").expect("MIN10FIX loads");
        assert!(!tsb_doc.badges.is_empty());

        // 6. AUD00388 -> System docs (ABS/AC/SRS/PO) from ENG/*.IDF
        let audi_links = cat.idf.read_mid_links("AUD00388");
        assert!(audi_links.count("abs") >= 1);
        let abs_doc = cat.load_doc("ABS", "AUD1ABS").expect("AUD1ABS loads");
        assert_eq!(abs_doc.family, "ABS");

        // 7. CIT00965 -> BD HTML doc + RT 16309 repair times
        let bd_doc = cat.load_doc("BD", "CIT14BD").expect("CIT14BD loads");
        assert_eq!(bd_doc.family, "BD");
        let rt = cat.load_rt(false, "16309").expect("RT 16309 loads");
        assert!(rt.items.len() >= 200);

        // 8. Timing belt doc from ENG/TB.IDF
        let (tb_proc, tb_doc) = cat.load_tb("ALF10DBM").expect("TB ALF10DBM loads");
        assert_eq!(tb_proc.get("type").and_then(Value::as_str), Some("timing-belt"));
        assert!(!tb_doc.grefs.is_empty());

        // 9. Embedded binary hotspots directly from BMP tail + WDCOLHOT wire colours (100189 + WDGRAPH 32810 repair!)
        let hs = cat
            .load_hotspots_for("100189", None, None)
            .expect("embedded hotspots 100189 decode directly from IDF");
        assert!(!hs.spots.is_empty());
        assert_eq!(hs.wd_colours.get("rt").map(String::as_str), Some("red"));
        let repaired_bmp = cat
            .idf
            .read_image("32810")
            .expect("WDGRAPH 32810 one-bit repair succeeds");
        assert!(image::load_from_memory(&repaired_bmp).is_ok());

        // 10. Global DTC search + detail + cross-doc mentions for P0420
        let (total, hits) = cat.search_dtc("P0420", "", 20);
        assert!(total >= 1);
        assert!(hits.iter().any(|h| h.code == "P0420"));
        let p0420 = cat.dtc_detail("P0420").expect("P0420 detail loads");
        assert!(!p0420.mentions.is_empty());

        // 11. ENG/GENERAL.IDF abbreviations, wire colour key, and EV/Hybrid/Gas warnings
        assert!(cat.general_ref.abbreviations.len() >= 250);
        assert!(cat.general_ref.wd_colours.len() >= 18);
        assert_eq!(cat.general_ref.wd_colour_map.len(), 326);
        assert_eq!(cat.general_ref.safety_warnings.len(), 3);

        // 12. F8 Vehicle Type filtering
        assert!(cat.count_for_vehicle_class(VehicleClass::Cars) > 15_000);
        assert!(cat.count_for_vehicle_class(VehicleClass::Vans) > 1_900);
        assert!(cat.count_for_vehicle_class(VehicleClass::Trucks) > 3_500);
        assert!(cat.count_for_vehicle_class(VehicleClass::Agricultural) > 100);
        assert!(cat.count_for_vehicle_class(VehicleClass::AltFuel) > 250);
    }
}
