//! Direct `.IDF` archive registry over an AutoData installation directory (`COMMON/`, `ENG/`, `GRAPHICS/`).
//! Opens only lightweight directory tables at startup and decrypts/decompresses individual records on demand.

use crate::config::{detect_language_subdir, find_ci_file, read_verinfo};
use crate::data::idf_reader::{build_key_ring, ChunkLoc, IdfArchive};
use crate::data::models::*;
use crate::data::parsers;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;

/// Priority scan order of graphics `.IDF` containers.
pub const IMG_SCAN_ORDER: &[(&str, &str)] = &[
    ("GRAPHICS", "WLSGRAPH.IDF"),
    ("GRAPHICS", "GD.IDF"),
    ("GRAPHICS", "SIGRAPH.IDF"),
    ("GRAPHICS", "WAGRAPH.IDF"),
    ("GRAPHICS", "ABSGRAPH.IDF"),
    ("GRAPHICS", "BDGRAPH.IDF"),
    ("GRAPHICS", "DTCGRAPH.IDF"),
    ("GRAPHICS", "ECLGRAPH.IDF"),
    ("GRAPHICS", "EMGRAPH.IDF"),
    ("GRAPHICS", "EPBGRAPH.IDF"),
    ("GRAPHICS", "KPGRAPH.IDF"),
    ("GRAPHICS", "POGRAPH.IDF"),
    ("GRAPHICS", "SB.IDF"),
    ("GRAPHICS", "TBGRAPH.IDF"),
    ("GRAPHICS", "TPMSGRAPH.IDF"),
    ("GRAPHICS", "TSBGRAPH.IDF"),
    ("GRAPHICS", "WDGRAPH.IDF"),
    ("GRAPHICS", "WDGRAPH_1.IDF"),
    ("COMMON", "TDGRAPH.IDF"),
    ("COMMON", "ACGRAPH.IDF"),
    ("COMMON", "SRSGRAPH.IDF"),
    ("COMMON", "GENBMP.IDF"),
    ("COMMON", "HLPBMP.IDF"),
    ("COMMON", "CATICONS.IDF"),
];

pub const LEGEND_FAMILIES: &[&str] = &["WD", "AC", "ABS", "EM", "ECL", "PO", "SRS", "SL", "DTC"];

pub struct IdfStore {
    pub img_archives: Vec<(String, IdfArchive)>,
    /// Uppercase graphic key -> `(archive_idx, actual_key, ChunkLoc)`
    pub img_index: HashMap<String, (usize, String, ChunkLoc)>,

    pub midlinks: IdfArchive,
    pub td: Option<IdfArchive>,
    pub wa: Option<IdfArchive>,
    pub tp: Option<IdfArchive>,
    pub sgint: Option<IdfArchive>,
    pub sgops: Option<IdfArchive>,
    pub rt: Option<IdfArchive>,
    pub rtincjob: Option<IdfArchive>,

    pub tdnotes: Option<IdfArchive>,
    pub tb: Option<IdfArchive>,
    pub tsb: Option<IdfArchive>,
    pub dtc: Option<IdfArchive>,
    pub eobd2: Option<IdfArchive>,

    /// Keyed by uppercase family stem (`ABS`, `AC`, `EM`, `BD`, `WD`, `WLS`, ...)
    pub doc_archives: HashMap<String, IdfArchive>,

    pub sgnotes: HashMap<String, (String, bool)>,
    pub gd_menus: HashMap<String, String>,

    tdnotes_cache: Mutex<HashMap<String, HashMap<String, TdNoteRecord>>>,
}

impl IdfStore {
    pub fn open_with_key(root: &Path, custom_key: Option<&str>) -> Result<Self, String> {
        let key_ring = build_key_ring(custom_key);
        let lang_sub = detect_language_subdir(root);
        let open_opt = |sub: &str, name: &str| -> Option<IdfArchive> {
            let p = find_ci_file(root, sub, name)?;
            IdfArchive::open_with_keys(&p, &key_ring).ok()
        };

        let midlinks_path = find_ci_file(root, "COMMON", "MIDLINKS.IDF")
            .ok_or_else(|| format!("COMMON/MIDLINKS.IDF not found under {}", root.display()))?;
        let midlinks = IdfArchive::open_with_keys(&midlinks_path, &key_ring).map_err(|err| {
            if let Some((prod, ver)) = read_verinfo(root) {
                format!(
                    "Could not decrypt AutoData archive (detected {prod} / VersionNo {ver}). \
                     Each AutoData release uses a different .IDF Blowfish key; built-in keys currently support AutoData 3.45 (CDA3.44 / 9.200). \
                     Enter the passphrase or 40-char SHA-1 hex key for {prod} in F3 Set-up -> Archive Key, or pick an AutoData 3.45 directory. ({err})"
                )
            } else {
                format!(
                    "Could not decrypt .IDF containers under {}. Check that this folder is a supported AutoData 3.45 (CDA3.44) archive or supply its Archive Key in F3 Set-up. ({err})",
                    root.display()
                )
            }
        })?;

        // Index all graphics containers (directory tables only: fast!)
        let mut img_archives = Vec::with_capacity(IMG_SCAN_ORDER.len());
        let mut img_index: HashMap<String, (usize, String, ChunkLoc)> =
            HashMap::with_capacity(70_000);
        for &(sub, name) in IMG_SCAN_ORDER {
            if let Some(arch) = open_opt(sub, name) {
                let idx = img_archives.len();
                for (k, &loc) in &arch.index {
                    img_index
                        .entry(k.to_uppercase())
                        .or_insert_with(|| (idx, k.clone(), loc));
                }
                img_archives.push((format!("{sub}/{name}"), arch));
            }
        }

        let td = open_opt("COMMON", "TD.IDF");
        let wa = open_opt("COMMON", "WA.IDF");
        let tp = open_opt("COMMON", "TP.IDF");
        let sgint = open_opt("COMMON", "SGINT.IDF");
        let sgops = open_opt("COMMON", "SGOPS.IDF");
        let rt = open_opt("COMMON", "RT.IDF");
        let rtincjob = open_opt("COMMON", "RTINCJOB.IDF");

        let tdnotes = open_opt(&lang_sub, "TDNOTES.IDF");
        let tb = open_opt(&lang_sub, "TB.IDF");
        let tsb = open_opt(&lang_sub, "TSB.IDF");
        let dtc = open_opt(&lang_sub, "DTC.IDF");
        let eobd2 = open_opt(&lang_sub, "EOBD2.IDF");

        let sgnotes = open_opt(&lang_sub, "SGNOTES.IDF")
            .map(|a| parsers::parse_sgnotes(&a))
            .unwrap_or_default();
        let gd_menus = open_opt("COMMON", "GENERAL.IDF")
            .map(|a| parsers::parse_gd_menus(&a))
            .unwrap_or_default();

        let eng_doc_families = [
            "ABS",
            "AC",
            "BD",
            "DIAPRESS",
            "ECL",
            "EM",
            "EMGEN",
            "EMTS",
            "EPB",
            "GUIDEDDIAG",
            "KP",
            "PO",
            "SD",
            "SGSUM",
            "SI",
            "SL",
            "SRS",
            "TPMS",
            "WANOTES",
            "WD",
            "WDCDHLP",
            "WLS",
        ];
        let mut doc_archives = HashMap::new();
        for fam in eng_doc_families {
            if let Some(arch) = open_opt(&lang_sub, &format!("{fam}.IDF")) {
                doc_archives.insert(fam.to_string(), arch);
            }
        }

        Ok(Self {
            img_archives,
            img_index,
            midlinks,
            td,
            wa,
            tp,
            sgint,
            sgops,
            rt,
            rtincjob,
            tdnotes,
            tb,
            tsb,
            dtc,
            eobd2,
            doc_archives,
            sgnotes,
            gd_menus,
            tdnotes_cache: Mutex::new(HashMap::new()),
        })
    }

    pub fn has_image(&self, key: &str) -> bool {
        self.img_index.contains_key(&key.trim().to_uppercase())
    }

    /// Read image bytes ready for decoding (trailing hotspot bytes stripped from BMPs).
    pub fn read_image(&self, key: &str) -> Option<Vec<u8>> {
        let (idx, actual_key, loc) = self.img_index.get(&key.trim().to_uppercase())?;
        let raw = self.img_archives[*idx].1.read_loc(actual_key, *loc)?;
        let (img_len, _, _, _) = parsers::parse_graphic_hotspots(&raw);
        Some(raw[..img_len].to_vec())
    }

    /// Read raw graphics chunk and extract its embedded binary hotspots (no external hotspots.json!).
    pub fn read_graphic_hotspots(
        &self,
        key: &str,
    ) -> Option<(String, f32, f32, Vec<ParsedSpot>)> {
        let (idx, actual_key, loc) = self.img_index.get(&key.trim().to_uppercase())?;
        let (source_name, arch) = &self.img_archives[*idx];
        let raw = arch.read_loc(actual_key, *loc)?;
        let (_, w, h, spots) = parsers::parse_graphic_hotspots(&raw);
        Some((source_name.clone(), w, h, spots))
    }

    pub fn read_mid_links(&self, mid: &str) -> MidLinks {
        let Some(raw) = self.midlinks.read_chunk(mid) else {
            return MidLinks::default();
        };
        parsers::parse_midlinks_chunk(
            &raw,
            &self.gd_menus,
            |k| self.has_image(k),
            |k| self.tb.as_ref().is_some_and(|a| a.contains_key(k)),
            |k| self.rtincjob.as_ref().is_some_and(|a| a.contains_key(k)),
        )
    }

    pub fn read_sgops(
        &self,
        key: &str,
        sg_lines: &HashMap<String, SgLineEntry>,
    ) -> HashMap<String, Vec<ServiceOperation>> {
        let Some(ref arch) = self.sgops else {
            return HashMap::new();
        };
        let Some(raw) = arch.read_chunk(key) else {
            return HashMap::new();
        };
        parsers::parse_sgops(&raw, sg_lines, &self.sgnotes)
    }

    /// Resolve one `<NoteRef>` directly from `ENG/TDNOTES.IDF` with per-chunk caching.
    pub fn lookup_tdnote(&self, root: &str, mid: &str, raw_nid: &str) -> Option<TdNoteRecord> {
        let tdnotes = self.tdnotes.as_ref()?;
        if mid.len() < 3 || raw_nid.trim().is_empty() {
            return None;
        }
        let prefix = match root.to_uppercase().as_str() {
            "PETROLDATA" => "PETNOTES",
            "DIESELDATA" => "DIENOTES",
            _ => return None,
        };
        let chunk_key = format!("{prefix}{}", &mid[..3].to_uppercase());
        if !tdnotes.contains_key(&chunk_key) {
            return None;
        }

        let mut cache = self.tdnotes_cache.lock().unwrap();
        if !cache.contains_key(&chunk_key) {
            let parsed = tdnotes
                .read_chunk(&chunk_key)
                .map(|raw| parsers::parse_tdnotes_chunk(&chunk_key, &raw))
                .unwrap_or_default();
            cache.insert(chunk_key.clone(), parsed);
        }

        let map = cache.get(&chunk_key)?;
        let raw_trim = raw_nid.trim();
        if raw_trim.chars().all(|c| c.is_ascii_digit()) {
            let stripped = raw_trim.trim_start_matches('0');
            let norm = if stripped.is_empty() { "0" } else { stripped };
            if let Some(hit) = map.get(norm) {
                return Some(hit.clone());
            }
        }
        map.get(raw_trim).cloned()
    }

    pub fn archive_for_family(&self, family: &str) -> Option<&IdfArchive> {
        let up = family.to_uppercase();
        match up.as_str() {
            "DTC" | "DTCDOCS" => self.dtc.as_ref(),
            "TB" => self.tb.as_ref(),
            "TSB" | "TSBDOC" => self.tsb.as_ref(),
            _ => self.doc_archives.get(&up),
        }
    }

    pub fn family_keys(&self, family: &str) -> Vec<String> {
        self.archive_for_family(family)
            .map(|a| a.keys.clone())
            .unwrap_or_default()
    }

    /// Extract document-scoped callout legends for `img_id` on demand from the referencing
    /// XML document(s) (no pre-built 103 MB `hotspots.json` required!).
    pub fn extract_legends_for_img(
        &self,
        img_id: &str,
        doc_hint: Option<&str>,
        vehicle_links: Option<&MidLinks>,
        spot_codes: &HashSet<String>,
    ) -> Vec<HotspotLegend> {
        let mut legends = Vec::new();
        let mut checked: HashSet<(String, String)> = HashSet::new();

        let mut check_doc = |fam: &str, key: &str| {
            let fam_u = fam.to_uppercase();
            let key_u = key.to_uppercase();
            if !checked.insert((fam_u.clone(), key_u)) {
                return;
            }
            if let Some(arch) = self.archive_for_family(&fam_u) {
                if let Some(raw) = arch.read_chunk(key) {
                    legends.extend(parsers::extract_doc_legends_for_img(
                        &fam_u, key, &raw, img_id, spot_codes,
                    ));
                }
            }
        };

        // 1. Check explicit doc_hint across legend-bearing XML families
        if let Some(hint) = doc_hint {
            let h = hint.trim();
            if !h.is_empty() {
                for &fam in LEGEND_FAMILIES {
                    if self.archive_for_family(fam).is_some_and(|a| a.contains_key(h)) {
                        check_doc(fam, h);
                    }
                }
            }
        }

        // 2. Check active vehicle's linked diagnostic/wiring documents
        if let Some(links) = vehicle_links {
            let pairs = [
                ("wd", "WD"),
                ("ac", "AC"),
                ("abs", "ABS"),
                ("em", "EM"),
                ("ecl", "ECL"),
                ("po", "PO"),
                ("srs", "SRS"),
                ("sl", "SL"),
                ("dtcdocs", "DTC"),
            ];
            for (lcat, fam) in pairs {
                for key in links.keys(lcat) {
                    check_doc(fam, key);
                }
            }
        }

        legends
    }
}
