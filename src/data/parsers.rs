//! Direct XML, HTML, and binary BMP-hotspot parsers for `.IDF` archive records.

use crate::data::idf_reader::{decode_cp1252, IdfArchive};
use crate::data::models::*;
use crate::data::td_groups::{group_for_item, is_fluid_group, is_torque_group};
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use regex::Regex;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

// ============================================================================
// XML tree mini-DOM helper (fast, resilient on Windows-1252 AutoData XML)
// ============================================================================

#[derive(Debug, Clone)]
pub struct XmlNode {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<XmlChild>,
}

#[derive(Debug, Clone)]
pub enum XmlChild {
    Text(String),
    Elem(XmlNode),
}

impl XmlNode {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn first_child(&self, name: &str) -> Option<&XmlNode> {
        self.children.iter().find_map(|c| match c {
            XmlChild::Elem(e) if e.tag == name => Some(e),
            _ => None,
        })
    }

    pub fn child_elems(&self) -> impl Iterator<Item = &XmlNode> {
        self.children.iter().filter_map(|c| match c {
            XmlChild::Elem(e) => Some(e),
            _ => None,
        })
    }

    pub fn child_text(&self, name: &str) -> String {
        self.first_child(name)
            .map(XmlNode::all_text)
            .unwrap_or_default()
    }

    pub fn all_text(&self) -> String {
        let mut out = String::new();
        self.collect_text(&mut out);
        out
    }

    fn collect_text(&self, out: &mut String) {
        for c in &self.children {
            match c {
                XmlChild::Text(t) => out.push_str(t),
                XmlChild::Elem(e) => e.collect_text(out),
            }
        }
    }

    pub fn iter_descendants<'a>(&'a self, name: &'a str, out: &mut Vec<&'a XmlNode>) {
        for c in &self.children {
            if let XmlChild::Elem(e) = c {
                if e.tag == name {
                    out.push(e);
                }
                e.iter_descendants(name, out);
            }
        }
    }
}

pub fn parse_xml_tree(xml: &str) -> Option<XmlNode> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().check_end_names = false;
    let mut stack: Vec<XmlNode> = Vec::new();
    let mut root: Option<XmlNode> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let node = node_from_start(e);
                stack.push(node);
            }
            Ok(Event::Empty(ref e)) => {
                let node = node_from_start(e);
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(XmlChild::Elem(node));
                } else if root.is_none() {
                    root = Some(node);
                }
            }
            Ok(Event::Text(ref t)) => {
                let txt = t.xml_content(XmlVersion::default()).into_owned();
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(XmlChild::Text(txt));
                }
            }
            Ok(Event::CData(ref c)) => {
                let txt = c.as_ref().to_string();
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(XmlChild::Text(txt));
                }
            }
            Ok(Event::GeneralRef(ref g)) => {
                let decoded = decode_entity_ref(g.as_ref());
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(XmlChild::Text(decoded));
                }
            }
            Ok(Event::End(_)) => {
                if let Some(finished) = stack.pop() {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(XmlChild::Elem(finished));
                    } else if root.is_none() {
                        root = Some(finished);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    if root.is_none() {
        root = stack.into_iter().next();
    }
    root
}

fn node_from_start(e: &BytesStart<'_>) -> XmlNode {
    let qn = e.name();
    let raw_tag = qn.as_ref();
    let tag = raw_tag
        .rsplit_once(':')
        .map(|(_, local)| local.to_string())
        .unwrap_or_else(|| raw_tag.to_string());
    let mut attrs = Vec::new();
    for a in e.attributes().flatten() {
        let k = a.key.as_ref().to_string();
        if let Ok(v) = a.normalized_value(XmlVersion::default()) {
            attrs.push((k, v.into_owned()));
        }
    }
    XmlNode {
        tag,
        attrs,
        children: Vec::new(),
    }
}

fn decode_entity_ref(name: &str) -> String {
    match name {
        "amp" => "&".into(),
        "lt" => "<".into(),
        "gt" => ">".into(),
        "quot" => "\"".into(),
        "apos" => "'".into(),
        "nbsp" => " ".into(),
        "deg" => "°".into(),
        "plusmn" => "±".into(),
        "micro" => "µ".into(),
        "Omega" => "Ω".into(),
        "infin" => "∞".into(),
        _ => {
            if let Some(hex) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                if let Ok(cp) = u32::from_str_radix(hex, 16) {
                    if let Some(c) = char::from_u32(cp) {
                        return c.to_string();
                    }
                }
            } else if let Some(dec) = name.strip_prefix('#') {
                if let Ok(cp) = dec.parse::<u32>() {
                    if let Some(c) = char::from_u32(cp) {
                        return c.to_string();
                    }
                }
            }
            format!("&{name};")
        }
    }
}

fn collapse_spaces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_sp = false;
    for ch in s.chars() {
        if ch == ' ' || ch == '\r' || ch == '\n' {
            if !prev_sp {
                out.push(' ');
                prev_sp = true;
            }
        } else {
            out.push(ch);
            prev_sp = false;
        }
    }
    out.trim().to_string()
}

fn collapse_inline_keep_newlines(s: &str) -> String {
    let mut lines = Vec::new();
    for line in s.lines() {
        let c = collapse_spaces(line);
        if !c.is_empty() {
            lines.push(c);
        }
    }
    lines.join("\n")
}

// ============================================================================
// 1. MIDS.IDF (<MIDInfo>)
// ============================================================================

#[derive(Debug, Default)]
pub struct MidInfoRaw {
    pub man: String,
    pub range: String,
    pub ltrs: String,
    pub fuel: String,
    pub ecode: String,
    pub power: String,
    pub tun: String,
    pub st_yr: String,
    pub end_yr: String,
    pub vehicle_type: String,
}

pub fn parse_midinfo(raw: &[u8]) -> Option<MidInfoRaw> {
    let text = decode_cp1252(raw);
    let mut reader = Reader::from_str(&text);
    reader.config_mut().trim_text(true);
    let mut info = MidInfoRaw::default();
    let mut cur_tag = String::new();
    let mut found_any = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                cur_tag = e.name().as_ref().to_string();
            }
            Ok(Event::Text(ref t)) => {
                if !cur_tag.is_empty() {
                    let val = t.xml_content(XmlVersion::default()).trim().to_string();
                    match cur_tag.as_str() {
                        "Man" => {
                            info.man = val;
                            found_any = true;
                        }
                        "Range" => info.range = val,
                        "ltrs" => info.ltrs = val,
                        "fuel" => info.fuel = val,
                        "ECode" => info.ecode = val,
                        "Power" => info.power = val,
                        "Tun" => info.tun = val,
                        "StYr" => info.st_yr = val,
                        "EndYr" => info.end_yr = val,
                        "Type" => info.vehicle_type = val,
                        _ => {}
                    }
                }
            }
            Ok(Event::End(_)) => cur_tag.clear(),
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    if found_any { Some(info) } else { None }
}

// ============================================================================
// 2. MIDLINKS.IDF (<MID ID="...">)
// ============================================================================

pub fn parse_gd_menus(common_general: &IdfArchive) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Some(raw) = common_general.read_chunk("SYSTEM TYPE CONFIG") else {
        return out;
    };
    let text = decode_cp1252(&raw);
    let Some(root) = parse_xml_tree(&text) else {
        return out;
    };
    for gd in root.child_elems().filter(|e| e.tag == "GDType") {
        if let Some(t) = gd.attr("type") {
            let menu = gd.child_text("Menu");
            let stem = menu
                .trim()
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or("")
                .split('.')
                .next()
                .unwrap_or("")
                .to_uppercase();
            if !stem.is_empty() {
                out.insert(t.trim().to_uppercase(), format!("{stem}_ENG"));
            }
        }
    }
    out
}

pub fn parse_midlinks_chunk(
    raw: &[u8],
    gd_menus: &HashMap<String, String>,
    has_image: impl Fn(&str) -> bool,
    has_tb_doc: impl Fn(&str) -> bool,
    has_rtinc_doc: impl Fn(&str) -> bool,
) -> MidLinks {
    let mut text = decode_cp1252(raw);
    if let Some(trimmed) = text.trim_end().strip_suffix("</AllLinks>") {
        text = trimmed.to_string();
    }

    let mut out = MidLinks::default();
    let mut reader = Reader::from_str(&text);
    reader.config_mut().trim_text(true);
    reader.config_mut().check_end_names = false;

    let mut cur_cat: Option<String> = None;
    let mut cur_type: Option<String> = None;
    let mut in_link = false;

    let push_unique = |map: &mut HashMap<String, Vec<String>>, cat: &str, val: String| {
        let entry = map.entry(cat.to_string()).or_default();
        if !entry.contains(&val) {
            entry.push(val);
        }
    };

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let qn = e.name();
                let tag = qn.as_ref();
                if tag == "Category" {
                    cur_cat = get_attr(e, "ID");
                    cur_type = get_attr(e, "Type");
                } else if tag == "Link" {
                    in_link = true;
                }
            }
            Ok(Event::Text(ref t)) => {
                if !in_link {
                    continue;
                }
                let Some(ref cat) = cur_cat else { continue };
                let val = t.xml_content(XmlVersion::default()).trim().to_string();
                if val.is_empty() || val.eq_ignore_ascii_case("none") {
                    continue;
                }

                if cur_type.as_deref() == Some("2") {
                    // Direct graphic links (Service Illustrations + direct WD*/subsystem diagrams).
                    // Multi-page wiring links can be slash-separated like "308694/308695/cd308696".
                    let pages: Vec<&str> = val.split('/').collect();
                    for (p_idx, part) in pages.iter().enumerate() {
                        let clean_id = part.trim().trim_start_matches("cd");
                        if clean_id.is_empty() || !has_image(clean_id) {
                            continue;
                        }
                        if let Some((group, title)) = classify_service_illustration(cat) {
                            let label = if pages.len() > 1 {
                                format!("{title} ({}/{})", p_idx + 1, pages.len())
                            } else {
                                title.to_string()
                            };
                            if !out.service_ills.iter().any(|x| x.img_id == clean_id && x.category_code == *cat) {
                                out.service_ills.push(ServiceIllustrationItem {
                                    category_code: cat.clone(),
                                    group,
                                    title: label,
                                    img_id: clean_id.to_string(),
                                });
                            }
                        }
                        if let Some((fam, title)) = classify_module_graphic(cat) {
                            let label = if pages.len() > 1 {
                                format!("{title} ({}/{})", p_idx + 1, pages.len())
                            } else {
                                title.to_string()
                            };
                            let list = out.type2_gfx.entry(fam.to_string()).or_default();
                            if !list.iter().any(|x| x.img_id == clean_id) {
                                list.push(DirectGraphicLink {
                                    category_code: cat.clone(),
                                    title: label,
                                    img_id: clean_id.to_string(),
                                });
                            }
                        }
                    }
                    continue;
                }

                // Document & data record links
                let up = val.to_uppercase();
                match cat.as_str() {
                    "TD" => {
                        let key = zero_pad_5(&val);
                        push_unique(&mut out.cats, "td", key);
                    }
                    "WAM" => {
                        let key = zero_pad_5(&val);
                        push_unique(&mut out.cats, "wa", key);
                    }
                    "TP" => {
                        let key = zero_pad_5(&val);
                        push_unique(&mut out.cats, "tp", key);
                    }
                    "RT" => {
                        let key = zero_pad_5(&val);
                        push_unique(&mut out.cats, "rt", key.clone());
                        if has_rtinc_doc(&key) {
                            push_unique(&mut out.cats, "rtincjob", key);
                        }
                    }
                    "SG" => {
                        push_unique(&mut out.cats, "sgint", up);
                    }
                    c if c.starts_with("SG") => {
                        // Regional schedules (SGGB, SGGER, etc.) also resolve into SGINT.IDF
                        push_unique(&mut out.cats, "sgint", up);
                    }
                    "DBM" => {
                        if up == "CHAIN" || up.ends_with("CH") {
                            out.timing_drive_hint = Some("timing-chain".to_string());
                        } else if up == "GEARS" || up == "GEAR" || up.ends_with("GR") {
                            out.timing_drive_hint = Some("timing-gears".to_string());
                        } else if out.timing_drive_hint.is_none() {
                            out.timing_drive_hint = Some("timing-belt".to_string());
                        }
                        if has_tb_doc(&up) {
                            push_unique(&mut out.cats, "tb", up);
                        }
                    }
                    "FIX" => push_unique(&mut out.cats, "tsb", up),
                    "BDR" => push_unique(&mut out.cats, "bd", up),
                    "EPB" => push_unique(&mut out.cats, "epb", up),
                    "GD" => {
                        let mapped = gd_menus.get(&up).cloned().unwrap_or(up);
                        push_unique(&mut out.cats, "guideddiag", mapped);
                    }
                    "TSS" => push_unique(&mut out.cats, "sgsum", up),
                    "TPMS" => push_unique(&mut out.cats, "tpms", up),
                    "DTC" | "DTCABS" | "DTCIM" | "DTCTRANS" => {
                        push_unique(&mut out.cats, "dtcdocs", up);
                    }
                    "EM" => push_unique(&mut out.cats, "em", up),
                    "EMGT" => push_unique(&mut out.cats, "emgen", up),
                    "EMTS" => push_unique(&mut out.cats, "emts", up),
                    "EMSL" => push_unique(&mut out.cats, "sl", up),
                    "PD" => push_unique(&mut out.cats, "po", up),
                    "AB" => push_unique(&mut out.cats, "srs", up),
                    "ABSF" => push_unique(&mut out.cats, "sd", up),
                    "AC" => push_unique(&mut out.cats, "ac", up),
                    "ABS" => push_unique(&mut out.cats, "abs", up),
                    "ECL" => push_unique(&mut out.cats, "ecl", up),
                    "KP" => push_unique(&mut out.cats, "kp", up),
                    "SI" => push_unique(&mut out.cats, "si", up),
                    "WD" => push_unique(&mut out.cats, "wd", up),
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let qn = e.name();
                let tag = qn.as_ref();
                if tag == "Link" {
                    in_link = false;
                } else if tag == "Category" {
                    cur_cat = None;
                    cur_type = None;
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }

    out
}

fn zero_pad_5(s: &str) -> String {
    let t = s.trim();
    if t.chars().all(|c| c.is_ascii_digit()) && t.len() < 5 {
        format!("{:0>5}", t)
    } else {
        t.to_string()
    }
}

// ============================================================================
// 3. SCRIPT.IDF, CDSCRSTR.IDF, SGNOTES.IDF, ENG/GENERAL.IDF
// ============================================================================

pub fn parse_script_tables(script: &IdfArchive) -> ScriptTables {
    let mut out = ScriptTables::default();

    let parse_items = |chunk_key: &str| -> HashMap<u32, ScriptLabelEntry> {
        let mut map = HashMap::new();
        let Some(raw) = script.read_chunk(chunk_key) else {
            return map;
        };
        let text = decode_cp1252(&raw);
        let Some(root) = parse_xml_tree(&text) else {
            return map;
        };
        let mut items = Vec::new();
        root.iter_descendants("ITEM", &mut items);
        for item in items {
            let Some(iid) = item.attr("ID").and_then(|s| s.trim().parse::<u32>().ok()) else {
                continue;
            };
            let left = collapse_spaces(&item.child_text("TEXTLEFT"));
            let right = collapse_spaces(&item.child_text("TEXTRIGHT"));
            if !left.is_empty() || !right.is_empty() {
                map.insert(iid, ScriptLabelEntry { left, right });
            }
        }
        map
    };

    out.petrol = parse_items("PET");
    out.diesel = parse_items("DIE");
    out.wa = parse_items("WA");
    out.rt = parse_items("RT");

    static OP_CODE_RE: OnceLock<Regex> = OnceLock::new();
    let op_re = OP_CODE_RE.get_or_init(|| Regex::new(r"^[A-Z]\d{1,2}\.\d{4}$").unwrap());
    for (&iid, entry) in &out.rt {
        if let Some(first_tok) = entry.left.split_whitespace().next() {
            if op_re.is_match(first_tok) {
                out.rt_code_to_id.insert(first_tok.to_string(), iid);
            }
        }
    }

    if let Some(raw) = script.read_chunk("SG") {
        let text = decode_cp1252(&raw);
        if let Some(root) = parse_xml_tree(&text) {
            let mut lines = Vec::new();
            root.iter_descendants("Line", &mut lines);
            for line in lines {
                if let Some(no) = line.attr("no") {
                    let op_ref = collapse_spaces(&line.child_text("op_ref"));
                    let op_text = collapse_spaces(&line.child_text("op_text"));
                    if !op_text.is_empty() {
                        out.sg_lines
                            .insert(no.trim().to_string(), SgLineEntry { op_ref, op_text });
                    }
                }
            }
        }
    }

    if let Some(raw) = script.read_chunk("ILLHEAD") {
        let text = decode_cp1252(&raw);
        if let Some(root) = parse_xml_tree(&text) {
            let mut items = Vec::new();
            root.iter_descendants("ITEM", &mut items);
            for item in items {
                if let (Some(iid), Some(txt)) = (item.attr("ID"), item.attr("TEXT")) {
                    let t = txt.trim();
                    if !t.is_empty() {
                        out.illhead
                            .entry(iid.trim().to_string())
                            .or_default()
                            .push(t.to_string());
                    }
                }
            }
        }
    }

    out
}

pub fn parse_cdscrstr(archive: &IdfArchive) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Some(raw) = archive.read_chunk("STRING") else {
        return map;
    };
    let text = decode_cp1252(&raw);
    let mut reader = Reader::from_str(&text);
    reader.config_mut().trim_text(true);
    let mut cur_id: Option<String> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                if e.name().as_ref() == "Text" {
                    cur_id = get_attr(e, "ID");
                }
            }
            Ok(Event::Text(ref t)) => {
                if let Some(ref id) = cur_id {
                    let s = t.xml_content(XmlVersion::default()).trim().to_string();
                    if !s.is_empty() {
                        map.insert(id.clone(), s);
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                if e.name().as_ref() == "Text" {
                    cur_id = None;
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    map
}

pub fn parse_sgnotes(archive: &IdfArchive) -> HashMap<String, (String, bool)> {
    let mut notes = HashMap::new();
    let Some(raw) = archive.read_chunk("SGNOTES") else {
        return notes;
    };
    let text = decode_cp1252(&raw);
    let mut reader = Reader::from_str(&text);
    reader.config_mut().trim_text(true);

    let mut cur_id: Option<String> = None;
    let mut cur_charge = false;
    let mut parts: Vec<String> = Vec::new();
    let mut in_txt = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                "txtno" => {
                    cur_id = get_attr(e, "ID");
                    cur_charge = get_attr(e, "AtAddCharge")
                        .is_some_and(|s| s.eq_ignore_ascii_case("T"));
                    parts.clear();
                }
                "txtx1" => in_txt = true,
                _ => {}
            },
            Ok(Event::Text(ref t)) => {
                if in_txt {
                    let s = t.xml_content(XmlVersion::default()).trim().to_string();
                    if !s.is_empty() {
                        parts.push(s);
                    }
                }
            }
            Ok(Event::End(ref e)) => match e.name().as_ref() {
                "txtx1" => in_txt = false,
                "txtno" => {
                    if let Some(nid) = cur_id.take() {
                        notes.insert(nid, (parts.join(" "), cur_charge));
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    notes
}

pub fn parse_general_ref(eng_general: &IdfArchive) -> GeneralRefData {
    let mut out = GeneralRefData::default();

    // 1. ABBREVIATIONS XHTML table
    if let Some(raw) = eng_general.read_chunk("ABBREVIATIONS") {
        let html = decode_cp1252(&raw);
        if let Ok(re) = Regex::new(
            r#"(?is)<tr[^>]*>\s*<td[^>]*class="Abbrev"[^>]*>(.*?)</td>\s*<td[^>]*class="Abbrevtext"[^>]*>(.*?)</td>\s*</tr>"#,
        ) {
            for cap in re.captures_iter(&html) {
                let code = clean_html_text(&cap[1]);
                let meaning = clean_html_text(&cap[2]);
                if !code.is_empty() && !meaning.is_empty() {
                    out.abbreviations.push(AbbrevEntry { code, meaning });
                }
            }
        }
    }

    // 2. WDCOLKEY HTML table + note
    if let Some(raw) = eng_general.read_chunk("WDCOLKEY") {
        let html = decode_cp1252(&raw);
        if let Ok(re) = Regex::new(r"(?is)<td[^>]*>(.*?)</td>") {
            for cap in re.captures_iter(&html) {
                let cell = clean_html_text(&cap[1]);
                if let Some((k, v)) = cell.split_once('=') {
                    let code = k.trim().to_string();
                    let name = v.trim().to_string();
                    if !code.is_empty() && !name.is_empty() {
                        out.wd_colours.push(WdColourEntry { code, name });
                    }
                }
            }
        }
        if let Ok(re_p) = Regex::new(r"(?is)<p[^>]*>(.*?)</p>") {
            if let Some(cap) = re_p.captures(&html) {
                out.wd_colour_note = clean_html_text(&cap[1]);
            }
        }
    }

    // 3. WDCOLHOT XML (all 326 wiring diagram hotspot colour combinations!)
    if let Some(raw) = eng_general.read_chunk("WDCOLHOT") {
        let xml = decode_cp1252(&raw).replace("<slh/>", "/");
        if let Some(root) = parse_xml_tree(&xml) {
            for col in root.child_elems().filter(|e| e.tag == "Colour") {
                if let Some(id) = col.attr("id") {
                    let val = collapse_spaces(&col.all_text());
                    if !val.is_empty() {
                        out.wd_colour_map.insert(id.trim().to_string(), val);
                    }
                }
            }
        }
    }

    // 4. Official EV / Hybrid / Gas safety warnings
    for key in ["WARN-ELECTRIC", "WARN-HYBRID-CD", "WARN-GAS"] {
        if let Some(raw) = eng_general.read_chunk(key) {
            let html = decode_cp1252(&raw);
            let title = Regex::new(r"(?is)<h1[^>]*>(.*?)</h1>")
                .ok()
                .and_then(|re| re.captures(&html))
                .map(|c| clean_html_text(&c[1]))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| key.to_string());
            let mut paragraphs = Vec::new();
            if let Ok(re_p) = Regex::new(r"(?is)<(?:p|li)[^>]*>(.*?)</(?:p|li)>") {
                for cap in re_p.captures_iter(&html) {
                    let txt = clean_html_text(&cap[1]);
                    if !txt.is_empty() {
                        paragraphs.push(txt);
                    }
                }
            }
            out.safety_warnings.push(SafetyWarningDoc {
                key: key.to_string(),
                title,
                paragraphs,
            });
        }
    }

    out
}

// ============================================================================
// 4. TD.IDF / WA.IDF + TDNOTES.IDF + On-the-fly Torque & Fluid Spec Summaries
// ============================================================================

pub fn parse_adb_sheet(
    raw: &[u8],
) -> Option<(String, BTreeMap<u32, String>, HashMap<u32, Vec<String>>)> {
    let text = decode_cp1252(raw);
    let root = parse_xml_tree(&text)?;
    let root_tag = root.tag.clone();
    let adb = root.first_child("ADB")?;

    let mut items = BTreeMap::new();
    let mut note_refs: HashMap<u32, Vec<String>> = HashMap::new();

    for item in adb.child_elems().filter(|e| e.tag == "ITEM") {
        let Some(iid) = item.attr("ID").and_then(|s| s.trim().parse::<u32>().ok()) else {
            continue;
        };
        let mut parts = String::new();
        let mut refs = Vec::new();
        flatten_td_item(item, &mut parts, &mut refs);
        let val = collapse_spaces(&parts);
        if !refs.is_empty() {
            note_refs.entry(iid).or_default().extend(refs.clone());
        }
        if !val.is_empty() {
            items.insert(iid, val);
        } else if !refs.is_empty() {
            items.insert(iid, tr_format!("See note {}", refs.join(", ")));
        }
    }

    Some((root_tag, items, note_refs))
}

fn flatten_td_item(node: &XmlNode, out: &mut String, refs: &mut Vec<String>) {
    for c in &node.children {
        match c {
            XmlChild::Text(t) => out.push_str(t),
            XmlChild::Elem(e) => match e.tag.as_str() {
                "GRef" | "GREF" => {
                    let inner = e.all_text();
                    let t = inner.trim();
                    if !t.is_empty() {
                        out.push_str(&format!(" [GRef:{t}] "));
                    }
                }
                "NoteRef" => {
                    let inner = e.all_text();
                    let t = inner.trim();
                    if !t.is_empty() {
                        refs.push(t.to_string());
                    }
                }
                "deg" => out.push('°'),
                "arr" => out.push('→'),
                "ohm" => out.push('Ω'),
                "inf" => out.push('∞'),
                "mic" => out.push('µ'),
                "dsh" => out.push_str(" - "),
                "DSH" => out.push('-'),
                "thq" => out.push_str(" 3/4 "),
                _ => flatten_td_item(e, out, refs),
            },
        }
    }
}

pub fn parse_tdnotes_chunk(chunk_key: &str, raw: &[u8]) -> HashMap<String, TdNoteRecord> {
    let mut map = HashMap::new();
    let text = decode_cp1252(raw);
    let Some(root) = parse_xml_tree(&text) else {
        return map;
    };
    for tn in root.child_elems().filter(|e| e.tag == "txtno") {
        let Some(nid) = tn.attr("ID").map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        let name = tn.attr("name").unwrap_or("").trim().to_string();
        let mut lines = Vec::new();
        for el in tn.child_elems() {
            let mut txt = String::new();
            let mut dummy = Vec::new();
            flatten_td_item(el, &mut txt, &mut dummy);
            let cleaned = collapse_spaces(&txt);
            if !cleaned.is_empty() {
                lines.push(cleaned);
            }
        }
        map.insert(
            nid.to_string(),
            TdNoteRecord {
                chunk_key: chunk_key.to_string(),
                note_id: nid.to_string(),
                name,
                lines,
            },
        );
    }
    map
}

/// Derive structured Torque & Fluid summary cards directly from parsed TD sheets so the
/// Technical Data sub-tabs cover every torque and fluid specification on demand.
pub fn derive_torque_and_fluid_cards(
    sheets: &[TdSheetRecord],
    labels_fn: impl Fn(&str) -> HashMap<u32, ResolvedFieldLabel>,
) -> (Vec<Value>, Vec<Value>) {
    let mut torques = Vec::new();
    let mut fluids = Vec::new();

    for sheet in sheets {
        let labels = labels_fn(&sheet.root);
        for (&iid, val) in &sheet.items {
            let grp = group_for_item(&sheet.root, iid);
            let lbl = labels.get(&iid);
            let name = lbl.map(|l| l.label.as_str()).unwrap_or("Specification");
            let unit = lbl.map(|l| l.right.as_str()).unwrap_or("");

            if is_torque_group(grp) {
                let notes_text: String = sheet
                    .notes
                    .get(&iid)
                    .map(|ns| {
                        ns.iter()
                            .flat_map(|n| n.lines.iter().cloned())
                            .collect::<Vec<_>>()
                            .join(" ")
                    })
                    .unwrap_or_default();
                let combined_low = format!("{val} {notes_text}").to_lowercase();
                let replace_bolts = combined_low.contains("renew")
                    || combined_low.contains("new bolts")
                    || combined_low.contains("replace bolts")
                    || combined_low.contains("new nut");
                let method = if val.contains('°') || unit.contains('°') {
                    "torque-angle"
                } else {
                    "torque"
                };
                let display_val = if unit.is_empty() || val.contains(unit) {
                    val.clone()
                } else {
                    format!("{val} {unit}")
                };
                let location = grp
                    .strip_prefix(tr!("Tightening torques > "))
                    .unwrap_or(tr!("Tightening torques"));
                torques.push(json!({
                    "location": location,
                    "fastener": name,
                    "method": method,
                    "reuse": if replace_bolts { "replace" } else { "standard" },
                    "threadCondition": notes_text,
                    "rawValue": display_val,
                }));
            } else if is_fluid_group(grp) {
                let system = grp
                    .strip_prefix(tr!("Lubricants and capacities > "))
                    .unwrap_or(tr!("Lubricants and capacities"));
                let display_val = if unit.is_empty() || val.contains(unit) {
                    val.clone()
                } else {
                    format!("{val} {unit}")
                };
                fluids.push(json!({
                    "system": system,
                    "itemLabel": name,
                    "unit": unit,
                    "value": display_val,
                }));
            }
        }
    }

    (torques, fluids)
}

// ============================================================================
// 5. TP.IDF, SGINT.IDF, SGOPS.IDF, RT.IDF, RTINCJOB.IDF
// ============================================================================

pub fn parse_tp(key: &str, raw: &[u8]) -> Option<TpRecord> {
    let text = decode_cp1252(raw);
    let root = parse_xml_tree(&text)?;
    let adb = root.first_child("ADB")?;
    let mut options = Vec::new();
    for opt in adb.child_elems().filter(|e| e.tag == "Option") {
        let mut submodels = Vec::new();
        for sub in opt.child_elems().filter(|e| e.tag == "SubModel") {
            submodels.push(TpSubmodel {
                name: collapse_spaces(&sub.child_text("Name")),
                front: collapse_spaces(&sub.child_text("Front")),
                rear: collapse_spaces(&sub.child_text("Rear")),
                laden_front: collapse_spaces(&sub.child_text("LadenFront")),
                laden_rear: collapse_spaces(&sub.child_text("LadenRear")),
            });
        }
        options.push(TpOption {
            rim_size: collapse_spaces(&opt.child_text("RimSize")),
            tyre_size: collapse_spaces(&opt.child_text("TyreSize")),
            submodels,
        });
    }
    Some(TpRecord {
        key: key.to_string(),
        model_desc: collapse_spaces(&adb.child_text("ModelDesc")),
        year: collapse_spaces(&adb.child_text("Year")),
        options,
    })
}

pub fn parse_sgint(
    raw: &[u8],
    cdscrstr: &HashMap<String, String>,
) -> Vec<ServiceIntervalRow> {
    let text = decode_cp1252(raw);
    let Some(root) = parse_xml_tree(&text) else {
        return Vec::new();
    };
    let mut services = Vec::new();
    let mut svc_nodes = Vec::new();
    root.iter_descendants("Service", &mut svc_nodes);
    for svc in svc_nodes {
        let var_id = svc.attr("var_id").unwrap_or("").trim().to_string();
        let disp_str_mths = svc.attr("dispStrMths").unwrap_or("").trim().to_string();
        let var_text = resolve_cdscr(cdscrstr, &var_id);
        let disp_str_text = resolve_cdscr(cdscrstr, &disp_str_mths);
        services.push(ServiceIntervalRow {
            seq: svc.child_text("Seq").trim().to_string(),
            kms: svc.child_text("Kms").trim().to_string(),
            miles: svc.child_text("Miles").trim().to_string(),
            months: svc.child_text("Months").trim().to_string(),
            hours: svc.child_text("Hours").trim().to_string(),
            std_time: svc.child_text("StdTime").trim().to_string(),
            at_std_time: svc.child_text("AtStdTime").trim().to_string(),
            add_serv: svc.attr("addServ").unwrap_or("").trim().to_string(),
            var_id,
            disp_str_mths,
            var_text,
            disp_str_text,
        });
    }
    services
}

fn resolve_cdscr(map: &HashMap<String, String>, code: &str) -> Option<String> {
    let c = code.trim();
    if c.is_empty() || c == "0" {
        return None;
    }
    if let Some(exact) = map.get(c) {
        return Some(exact.clone());
    }
    // Composite comma-separated display string IDs (e.g. "123,456")
    if c.contains(',') {
        let parts: Vec<String> = c
            .split(',')
            .filter_map(|p| map.get(p.trim()).cloned())
            .collect();
        if !parts.is_empty() {
            return Some(parts.join(" "));
        }
    }
    None
}

pub fn parse_sgops(
    raw: &[u8],
    sg_lines: &HashMap<String, SgLineEntry>,
    sgnotes: &HashMap<String, (String, bool)>,
) -> HashMap<String, Vec<ServiceOperation>> {
    let mut ops: HashMap<String, Vec<ServiceOperation>> = HashMap::new();
    let text = decode_cp1252(raw);
    let mut reader = Reader::from_str(&text);
    reader.config_mut().trim_text(true);

    let mut cur_seq: Option<String> = None;
    let mut cur_lines: Vec<(Vec<u32>, usize, ServiceOperation)> = Vec::new();
    let mut cur_line: Option<ServiceOperation> = None;
    let mut in_noteref = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                "Operation" => {
                    cur_seq = get_attr(e, "Seq");
                    cur_lines.clear();
                }
                "Line" => {
                    if let Some(lid) = get_attr(e, "ID") {
                        let info = sg_lines.get(&lid);
                        let op_ref = info.map(|i| i.op_ref.trim().to_string()).unwrap_or_default();
                        let op_text = info
                            .map(|i| i.op_text.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| format!("Line {lid}"));
                        cur_line = Some(ServiceOperation {
                            line_id: lid,
                            op_ref,
                            op_text,
                            note_ref: None,
                            note: None,
                            at_add_charge: false,
                        });
                    }
                }
                "NoteRef" => in_noteref = true,
                _ => {}
            },
            Ok(Event::Empty(ref e)) => {
                if e.name().as_ref() == "Line" {
                    if let Some(lid) = get_attr(e, "ID") {
                        let info = sg_lines.get(&lid);
                        let op_ref = info.map(|i| i.op_ref.trim().to_string()).unwrap_or_default();
                        let op_text = info
                            .map(|i| i.op_text.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| format!("Line {lid}"));
                        let sk = op_ref_sort_key(&op_ref);
                        let idx = cur_lines.len();
                        cur_lines.push((
                            sk,
                            idx,
                            ServiceOperation {
                                line_id: lid,
                                op_ref,
                                op_text,
                                note_ref: None,
                                note: None,
                                at_add_charge: false,
                            },
                        ));
                    }
                }
            }
            Ok(Event::Text(ref t)) => {
                if in_noteref {
                    if let Some(ref mut line) = cur_line {
                        let nr = t.xml_content(XmlVersion::default()).trim().to_string();
                        if !nr.is_empty() {
                            if let Some((ntxt, charge)) = sgnotes.get(&nr) {
                                line.note = Some(ntxt.clone());
                                line.at_add_charge = *charge;
                            }
                            line.note_ref = Some(nr);
                        }
                    }
                }
            }
            Ok(Event::End(ref e)) => match e.name().as_ref() {
                "NoteRef" => in_noteref = false,
                "Line" => {
                    if let Some(line) = cur_line.take() {
                        let sk = op_ref_sort_key(&line.op_ref);
                        let idx = cur_lines.len();
                        cur_lines.push((sk, idx, line));
                    }
                }
                "Operation" => {
                    if let Some(seq) = cur_seq.take() {
                        cur_lines.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
                        ops.insert(seq, cur_lines.drain(..).map(|x| x.2).collect());
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    ops
}

pub fn parse_rt(
    key: &str,
    raw: &[u8],
    script: &ScriptTables,
) -> Option<RtRecord> {
    let text = decode_cp1252(raw);
    let root = parse_xml_tree(&text)?;
    let root_tag = root.tag.clone();
    let adb = root.first_child("ADB")?;

    let mut model_parts = Vec::new();
    let mut rows = Vec::new();

    if root_tag == "IncJobs" {
        for (idx, task) in adb.child_elems().filter(|e| e.tag == "MainTask").enumerate() {
            let main_code = task.attr("ID").unwrap_or("").trim();
            let main_label = script
                .rt_code_to_id
                .get(main_code)
                .and_then(|id| script.rt.get(id))
                .map(|l| {
                    if !l.left.is_empty() {
                        l.left.clone()
                    } else {
                        l.right.clone()
                    }
                })
                .unwrap_or_else(|| main_code.to_string());

            let inc_names: Vec<String> = task
                .child_elems()
                .filter(|e| e.tag == "IncJob")
                .map(|j| {
                    let c = j.all_text().trim().to_string();
                    script
                        .rt_code_to_id
                        .get(&c)
                        .and_then(|id| script.rt.get(id))
                        .map(|l| {
                            if !l.left.is_empty() {
                                l.left.clone()
                            } else {
                                c.clone()
                            }
                        })
                        .unwrap_or(c)
                })
                .filter(|s| !s.is_empty())
                .collect();

            if !main_label.is_empty() {
                rows.push(RtItemRow {
                    item_id: (idx + 1) as u32,
                    label: main_label,
                    right: format!("{} included", inc_names.len()),
                    value: inc_names.join("; "),
                    hours: None,
                });
            }
        }
    } else {
        for item in adb.child_elems().filter(|e| e.tag == "ITEM") {
            let Some(id) = item.attr("ID").and_then(|s| s.trim().parse::<u32>().ok()) else {
                continue;
            };
            let mut val_txt = String::new();
            let mut _refs = Vec::new();
            flatten_td_item(item, &mut val_txt, &mut _refs);
            let trimmed = collapse_spaces(&val_txt);
            if trimmed.is_empty() {
                continue;
            }
            if matches!(id, 2 | 3 | 6) {
                model_parts.push(trimmed);
                continue;
            }
            if id == 1 {
                continue;
            }
            let lbl_entry = script.rt.get(&id);
            let left = lbl_entry.map(|l| l.left.trim()).unwrap_or("");
            let right_raw = lbl_entry.map(|l| l.right.trim()).unwrap_or("");
            let display_label = if !left.is_empty() {
                left.to_string()
            } else if !right_raw.is_empty() {
                right_raw.to_string()
            } else {
                format!("Operation #{id}")
            };
            let right = if !left.is_empty() && !right_raw.is_empty() {
                right_raw.to_string()
            } else {
                String::new()
            };
            let hours = trimmed.replace(',', ".").parse::<f64>().ok();
            rows.push(RtItemRow {
                item_id: id,
                label: display_label,
                right,
                value: trimmed,
                hours,
            });
        }
        rows.sort_by_key(|r| r.item_id);
    }

    Some(RtRecord {
        key: key.to_string(),
        root: root_tag,
        model_hint: model_parts.join(" · "),
        items: rows,
    })
}

// ============================================================================
// 6. EOBD2.IDF & DTC.IDF (Global 6,927 DTC Registry + Vehicle DTC Docs)
// ============================================================================

fn dtc_code_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[PCBU][0-3][0-9A-F]{3}(?:-[0-9A-F]{2})?$").unwrap())
}

pub fn dtc_namespace(code: &str) -> String {
    let bytes = code.as_bytes();
    if bytes.len() >= 2 && bytes[0] == b'P' && matches!(bytes[1], b'0' | b'2' | b'3') {
        "sae-p".to_string()
    } else if !bytes.is_empty() {
        format!("oem-{}", (bytes[0] as char).to_ascii_lowercase())
    } else {
        "generic".to_string()
    }
}

pub fn parse_eobd2_chunk(raw: &[u8]) -> Vec<DtcSummary> {
    let text = decode_cp1252(raw);
    let Some(root) = parse_xml_tree(&text) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    let mut elems = Vec::new();
    root.iter_descendants("tf3d1", &mut elems);
    let re = dtc_code_re();
    for el in elems {
        let (cells, _) = render_inline_cells(el);
        if cells.is_empty() {
            continue;
        }
        let code = cells[0].to_uppercase().replace(' ', "");
        if !re.is_match(&code) {
            continue;
        }
        rows.push(DtcSummary {
            id: format!("dtc:{code}"),
            namespace: dtc_namespace(&code),
            code,
            title: cells.get(1).cloned().unwrap_or_default(),
            cause: cells.get(2).cloned().unwrap_or_default(),
        });
    }
    rows
}

pub fn parse_dtc_chunk(key: &str, raw: &[u8]) -> Option<(DocView, Vec<DtcSummary>)> {
    let text = decode_cp1252(raw);
    let root = parse_xml_tree(&text)?;
    let main = root.first_child("maintext")?;

    let mut blocks = Vec::new();
    let mut all_grefs = Vec::new();
    let mut seen_grefs = HashSet::new();
    let mut system = String::new();
    let mut dtcs = Vec::new();
    let re = dtc_code_re();

    for el in main.child_elems() {
        let tag = el.tag.as_str();
        let (cells, grefs) = render_inline_cells(el);
        for g in &grefs {
            if seen_grefs.insert(g.clone()) {
                all_grefs.push(g.clone());
            }
        }
        let joined = cells.join("\t");
        if tag.starts_with("txhd") {
            let lvl = tag
                .chars()
                .last()
                .and_then(|c| c.to_digit(10))
                .unwrap_or(1) as u64;
            if lvl == 2 && system.is_empty() && !joined.is_empty() {
                system = joined.clone();
            }
            blocks.push(json!({"tag": tag, "type": "heading", "level": lvl, "text": joined}));
        } else if tag == "tf3h2" || tag == "tf4h2" || tag == "tf2h2" {
            blocks.push(json!({"tag": tag, "type": "table-header", "cells": cells, "text": joined}));
        } else if tag == "tf3d1" || tag == "tf4d1" || tag == "tf2d1" {
            if let Some(first) = cells.first() {
                let code = first.to_uppercase().replace(' ', "");
                if re.is_match(&code) {
                    dtcs.push(DtcSummary {
                        id: format!("dtc:{code}"),
                        namespace: dtc_namespace(&code),
                        code,
                        title: cells.get(1).cloned().unwrap_or_default(),
                        cause: cells.get(2).cloned().unwrap_or_default(),
                    });
                }
            }
            blocks.push(json!({"tag": tag, "type": "table-row", "cells": cells, "text": joined}));
        } else if tag == "txbsc" || tag == "txbos" {
            blocks.push(json!({"tag": tag, "type": "para", "text": joined}));
        } else {
            let btype = if tag.contains("nts") || tag.contains("ntb") {
                "note"
            } else if cells.len() > 1 {
                "table-row"
            } else {
                "para"
            };
            if cells.len() > 1 {
                blocks.push(json!({"tag": tag, "type": btype, "cells": cells, "text": joined}));
            } else {
                blocks.push(json!({"tag": tag, "type": btype, "text": joined}));
            }
        }
    }

    let title = if system.is_empty() {
        key.to_string()
    } else {
        system.clone()
    };
    let doc = DocView {
        key: key.to_string(),
        family: "DTC".to_string(),
        title,
        subtitle: system.clone(),
        badges: Vec::new(),
        grefs: all_grefs.clone(),
        raw: json!({
            "kind": "dtc-doc",
            "doc": key,
            "system": system,
            "grefs": all_grefs,
            "blocks": blocks,
        }),
    };
    Some((doc, dtcs))
}

// ============================================================================
// 7. DiagDocs (ABS/AC/ECL/KP/PO/SD/SI/SL/SRS/WD/DIAPRESS) + EM/EMTS/EMGEN
// ============================================================================

pub fn parse_diag_or_em_doc(family: &str, key: &str, raw: &[u8]) -> Option<DocView> {
    let mut xml = decode_cp1252(raw);
    // Known malformed tags in shipped `.IDF` XML records
    if family == "AC" && key.eq_ignore_ascii_case("SAA13AC") {
        xml = xml.replace("<GRef</GRef>>", "<GRef/>");
    } else if family == "ECL" && key.eq_ignore_ascii_case("HYU8ECL") {
        xml = xml.replace("<DSH></ttdd1>", "<DSH/></ttdd1>");
    } else if family == "EM" && key.eq_ignore_ascii_case("OPL2EM") {
        xml = xml.replace("<T/</GRef>", "<T/>");
    }

    let root = parse_xml_tree(&xml)?;
    let main = root.first_child("maintext")?;

    let mut head = Map::new();
    if let Some(head_el) = root.first_child("head") {
        for ch in head_el.child_elems() {
            let (cells, _) = render_inline_cells(ch);
            let txt = cells.join("\t").trim().to_string();
            if !txt.is_empty() {
                if let Some(prev) = head.get(&ch.tag).and_then(Value::as_str) {
                    head.insert(ch.tag.clone(), Value::String(format!("{prev}\n{txt}")));
                } else {
                    head.insert(ch.tag.clone(), Value::String(txt));
                }
            }
        }
    }

    let mut blocks = Vec::new();
    let mut all_grefs = Vec::new();
    let mut seen_grefs = HashSet::new();

    for el in main.child_elems() {
        let tag = el.tag.as_str();
        let base = strip_handed_suffix(tag);
        let (mut cells, grefs) = render_inline_cells(el);
        for g in &grefs {
            if seen_grefs.insert(g.clone()) {
                all_grefs.push(g.clone());
            }
        }
        let text = cells.join("\t");
        if tag == "txhd" && text.is_empty() && grefs.is_empty() {
            continue;
        }

        let mut blk = Map::new();
        blk.insert("tag".into(), json!(tag));
        blk.insert("text".into(), json!(text));
        if !grefs.is_empty() {
            blk.insert("grefs".into(), json!(grefs));
        }

        let kind = if base == "wdccd" {
            cells = text
                .split('#')
                .map(|s| collapse_spaces(&s.replace('\t', " ")))
                .filter(|s| !s.is_empty())
                .collect();
            "wire-colours"
        } else if matches!(base, "ttdh1" | "tw2h1" | "tbhd1" | "txk1h") {
            "table-title"
        } else if is_table_header_tag(base) {
            "table-header"
        } else if is_table_row_tag(base) {
            "table-row"
        } else if matches!(base, "txk11" | "txk12") && cells.len() > 1 {
            "table-row"
        } else if base == "lkno" {
            cells.insert(0, el.attr("ID").unwrap_or("").to_string());
            "table-row"
        } else if matches!(base, "tillr" | "caploc") {
            "illust"
        } else if let Some(lvl) = heading_level(base) {
            if !grefs.is_empty() && matches!(base, "txhd6b" | "txhd6mp" | "txhd6wd" | "txhd6" | "txhd6a") {
                blk.insert("level".into(), json!(lvl));
                "diagram-ref"
            } else {
                blk.insert("level".into(), json!(lvl));
                "heading"
            }
        } else if base.starts_with("txnts") || base.starts_with("taftn") || base == "txntb" {
            "note"
        } else if matches!(base, "txtx1" | "txboc" | "txtno") {
            "note-step"
        } else {
            "para"
        };

        blk.insert("type".into(), json!(kind));
        if matches!(kind, "table-header" | "table-row" | "wire-colours") || cells.len() > 1 {
            blk.insert("cells".into(), json!(cells));
        }
        blocks.push(Value::Object(blk));
    }

    let system = family_system_name(family).to_string();
    let title = head
        .get("title")
        .and_then(Value::as_str)
        .or_else(|| head.get("mdsy1").and_then(Value::as_str))
        .or_else(|| {
            blocks.iter().find_map(|b| {
                if b.get("type").and_then(Value::as_str) == Some("heading") {
                    let t = b.get("text").and_then(Value::as_str).unwrap_or("").trim();
                    if !t.is_empty() && !t.eq_ignore_ascii_case("Main Text") {
                        return Some(t);
                    }
                }
                None
            })
        })
        .unwrap_or(key)
        .to_string();

    let subtitle = head
        .get("mdsy2")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| system.clone());

    Some(DocView {
        key: key.to_string(),
        family: family.to_uppercase(),
        title,
        subtitle,
        badges: Vec::new(),
        grefs: all_grefs.clone(),
        raw: json!({
            "kind": "diag-doc",
            "family": family.to_uppercase(),
            "doc": key,
            "system": system,
            "head": Value::Object(head),
            "grefs": all_grefs,
            "blocks": blocks,
        }),
    })
}

// ============================================================================
// 8. TSB.IDF (Known Fixes & Technical Service Bulletins)
// ============================================================================

pub fn parse_tsb_doc(key: &str, raw: &[u8]) -> Option<DocView> {
    let mut xml = decode_cp1252(raw);
    // Known unclosed <inf> in FOR91FIX
    if xml.contains("<inf>") && !xml.contains("</inf>") {
        xml = xml.replace("<inf>", "<inf/>");
    }
    let root = parse_xml_tree(&xml)?;
    let main = root.first_child("maintext")?;

    let mut title = String::new();
    let mut problem_headline = String::new();
    let mut fixsc = String::new();
    let mut fixtypes: Vec<String> = Vec::new();
    let mut section = String::from("header");
    let mut part_headers: Vec<String> = vec![
        tr!("Description").into(),
        tr!("Part number").into(),
        tr!("Quantity").into(),
    ];
    let mut parts_rows: Vec<Value> = Vec::new();
    let mut blocks: Vec<Value> = Vec::new();
    let mut all_grefs: Vec<String> = Vec::new();
    let mut seen_grefs: HashSet<String> = HashSet::new();

    for el in main.child_elems() {
        let tag = el.tag.as_str();
        let base = strip_handed_suffix(tag);
        let (cells, grefs) = render_inline_cells(el);
        for g in &grefs {
            if seen_grefs.insert(g.clone()) {
                all_grefs.push(g.clone());
            }
        }
        let text = cells.join("\t");

        match base {
            "txhd1" => {
                if title.is_empty() && !text.is_empty() {
                    title = text.clone();
                }
                blocks.push(json!({"tag": tag, "type": "heading", "level": 1, "text": text}));
            }
            "fixsc" => {
                fixsc = text.clone();
                blocks.push(json!({"tag": tag, "type": "classification", "text": text}));
            }
            "fixtype" => {
                if !text.is_empty() && !fixtypes.contains(&text) {
                    fixtypes.push(text.clone());
                }
                blocks.push(json!({"tag": tag, "type": "system", "text": text}));
            }
            "txhd2" | "txhd3" => {
                let lvl = if base == "txhd2" { 2 } else { 3 };
                section = text.to_lowercase();
                blocks.push(json!({"tag": tag, "type": "heading", "level": lvl, "section": section, "text": text}));
            }
            "txhd4" => {
                blocks.push(json!({"tag": tag, "type": "heading", "level": 4, "section": section, "text": text}));
            }
            "tillr" => {
                blocks.push(json!({"tag": tag, "type": "illustration", "text": text, "grefs": grefs}));
            }
            "tf3h1" | "tf4h1" => {
                blocks.push(json!({"tag": tag, "type": "heading", "level": 4, "text": text}));
            }
            "tf3h2" | "tf4h2" => {
                if !cells.is_empty() {
                    part_headers = cells.clone();
                }
                blocks.push(json!({"tag": tag, "type": "table-header", "cells": cells, "text": text}));
            }
            "tf3d1" | "tf4d1" => {
                let mut part_obj = Map::new();
                for (hdr, val) in part_headers.iter().zip(cells.iter()) {
                    let low = hdr.to_lowercase();
                    if low.contains("part number") || low.contains("catalogue number") {
                        part_obj.insert("part_number".into(), json!(val));
                    } else if low == "description" {
                        part_obj.insert("description".into(), json!(val));
                    } else if low == "quantity" {
                        part_obj.insert("quantity".into(), json!(val));
                    }
                }
                if part_obj.contains_key("description") || part_obj.contains_key("part_number") {
                    parts_rows.push(Value::Object(part_obj));
                }
                blocks.push(json!({"tag": tag, "type": "table-row", "cells": cells, "text": text}));
            }
            "txnts" => {
                blocks.push(json!({"tag": tag, "type": "note", "text": text}));
            }
            "txbos" | "txbsc" | "txboc" => {
                if section == "problem" && problem_headline.is_empty() && !text.is_empty() {
                    problem_headline = text.clone();
                }
                blocks.push(json!({"tag": tag, "type": "list-item", "text": text}));
            }
            _ => {
                if !text.is_empty() {
                    blocks.push(json!({"tag": tag, "type": "para", "text": text}));
                }
            }
        }
    }

    let mut badges = Vec::new();
    if !fixsc.is_empty() {
        badges.push(fixsc.clone());
    }
    badges.extend(fixtypes.iter().cloned());

    let final_title = if !problem_headline.is_empty() {
        problem_headline
    } else if !title.is_empty() && !title.eq_ignore_ascii_case("Known fixes and bulletins") {
        title
    } else if !fixtypes.is_empty() {
        fixtypes.join(" / ")
    } else {
        key.to_string()
    };

    Some(DocView {
        key: key.to_string(),
        family: "TSB".to_string(),
        title: final_title,
        subtitle: fixsc.clone(),
        badges,
        grefs: all_grefs.clone(),
        raw: json!({
            "kind": "tsb-doc",
            "doc": key,
            "fixsc": fixsc,
            "fixtypes": fixtypes,
            "parts": parts_rows,
            "grefs": all_grefs,
            "blocks": blocks,
        }),
    })
}

// ============================================================================
// 9. TB.IDF (Timing Belts / Chains / Gears - Structured Procedure + Raw DocView)
// ============================================================================

pub fn parse_tb_doc_and_procedure(key: &str, raw: &[u8]) -> Option<(Value, DocView)> {
    static DIGIT_TAG_RE: OnceLock<Regex> = OnceLock::new();
    let d_re = DIGIT_TAG_RE.get_or_init(|| Regex::new(r"<(\d+)>").unwrap());
    let decoded = decode_cp1252(raw);
    let xml = d_re.replace_all(&decoded, "&lt;$1&gt;");
    let root = parse_xml_tree(&xml)?;
    let main = root.first_child("maintext")?;

    let up_key = key.to_uppercase();
    let mut drive_type = if up_key.ends_with("CH") {
        "timing-chain"
    } else if up_key.ends_with("GR") {
        "timing-gears"
    } else {
        "timing-belt"
    };

    let mut title = String::new();
    let mut section = String::from("procedure");
    let mut interval_notes: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut special_tools: Vec<String> = Vec::new();
    let mut prerequisites: Vec<String> = Vec::new();
    let mut steps: Vec<Value> = Vec::new();
    let mut blocks: Vec<Value> = Vec::new();
    let mut all_grefs: Vec<String> = Vec::new();
    let mut seen_grefs: HashSet<String> = HashSet::new();

    static MARK_RE: OnceLock<Regex> = OnceLock::new();
    let mark_re = MARK_RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:mark|marks|align|aligned|alignment|tdc|btdc|atdc|notch|slot|hole|pin|locking\s+tool|locking\s+pins?|setting\s+tool|coloured\s+link|timing\s+mark|keyway|dowel)\b",
        )
        .unwrap()
    });

    for el in main.child_elems() {
        let tag = el.tag.as_str();
        // Skip non-English/regional duplicate headings/notes when EU/UK English covers them
        let is_regional_other = tag.starts_with("DAN")
            || tag.starts_with("NOR")
            || tag.starts_with("SWE")
            || tag.starts_with("FIN")
            || tag.starts_with("DUT");

        let (cells, grefs) = render_inline_cells(el);
        for g in &grefs {
            if seen_grefs.insert(g.clone()) {
                all_grefs.push(g.clone());
            }
        }
        let text = cells.join("\t");
        if text.is_empty() && grefs.is_empty() {
            continue;
        }

        let norm_tag = tag
            .strip_prefix("xeu")
            .or_else(|| tag.strip_prefix("xuk"))
            .unwrap_or(tag);

        if norm_tag.starts_with("txhd") {
            let lvl = norm_tag
                .chars()
                .last()
                .and_then(|c| c.to_digit(10))
                .unwrap_or(2) as u64;
            if !is_regional_other {
                blocks.push(json!({"tag": tag, "type": "heading", "level": lvl, "text": text}));
                if lvl == 1 && !text.eq_ignore_ascii_case("Main Text") && title.is_empty() {
                    let low = text.to_lowercase();
                    if low.contains("chain") {
                        drive_type = "timing-chain";
                    } else if low.contains("gear") {
                        drive_type = "timing-gears";
                    }
                    title = text.clone();
                } else if lvl >= 2 {
                    let low = text.to_lowercase();
                    section = if low.contains("interval") {
                        "intervals"
                    } else if low.contains("engine damage") || low.contains("damage") {
                        "damage"
                    } else if low.contains("repair time") {
                        "repair_times"
                    } else if low.contains("special tool") {
                        "special_tools"
                    } else if low.contains("precaution") {
                        "precautions"
                    } else {
                        "procedure"
                    }
                    .to_string();
                }
            }
            continue;
        }

        if is_regional_other {
            continue;
        }

        let btype = if cells.len() > 1 {
            "table-row"
        } else if norm_tag.contains("ntb") || norm_tag.contains("nts") {
            "note"
        } else if matches!(norm_tag, "txbss" | "txbos" | "txbsc") {
            "list-item"
        } else {
            "para"
        };
        if cells.len() > 1 {
            blocks.push(json!({"tag": tag, "type": btype, "cells": cells, "text": text}));
        } else {
            blocks.push(json!({"tag": tag, "type": btype, "text": text}));
        }

        match section.as_str() {
            "intervals" => {
                if !tag.starts_with("xuk") || interval_notes.is_empty() {
                    interval_notes.push(text);
                }
            }
            "damage" => {
                if !warnings.contains(&text) {
                    warnings.push(text);
                }
            }
            "special_tools" => {
                special_tools.push(text);
            }
            "precautions" => {
                if text.starts_with("CAUTION")
                    || text.starts_with("WARNING")
                    || text.starts_with("Do NOT")
                {
                    if !warnings.contains(&text) {
                        warnings.push(text);
                    }
                } else {
                    prerequisites.push(text);
                }
            }
            "repair_times" => {}
            _ => {
                let is_mark = mark_re.is_match(&text);
                steps.push(json!({
                    "instruction": text,
                    "alignmentMark": is_mark,
                }));
            }
        }
    }

    let clean_title = if title.is_empty() {
        format!("Timing Procedure ({key})")
    } else {
        title
    };

    let mut proc_obj = json!({
        "id": key,
        "title": clean_title,
        "type": drive_type,
        "warnings": warnings,
        "specialTools": special_tools,
        "prerequisites": prerequisites,
        "steps": steps,
        "document": { "uri": format!("tb#{key}") },
    });
    if !interval_notes.is_empty() {
        proc_obj.as_object_mut().unwrap().insert(
            "timing_interval".to_string(),
            json!({
                "intervalPolicy": "Replacement Interval Guide",
                "notes": interval_notes.join(" "),
            }),
        );
    }

    let doc = DocView {
        key: key.to_string(),
        family: "TB".to_string(),
        title: clean_title,
        subtitle: drive_type.to_string(),
        badges: vec![drive_type.to_string()],
        grefs: all_grefs.clone(),
        raw: json!({
            "kind": "tb-doc",
            "doc": key,
            "drive_type": drive_type,
            "grefs": all_grefs,
            "blocks": blocks,
        }),
    };
    Some((proc_obj, doc))
}

// ============================================================================
// 10. HTML Docs (BD, EPB, GUIDEDDIAG, SGSUM, TPMS, WANOTES, WDCDHLP, WLS)
// ============================================================================

pub fn parse_html_doc(family: &str, key: &str, raw: &[u8]) -> Option<DocView> {
    let html = decode_cp1252(raw);

    let mut title = String::new();
    let mut blocks: Vec<Value> = Vec::new();
    let mut all_grefs: Vec<String> = Vec::new();
    let mut seen_grefs: HashSet<String> = HashSet::new();

    if let Ok(re_t) = Regex::new(r"(?is)<title[^>]*>(.*?)</title>") {
        if let Some(cap) = re_t.captures(&html) {
            title = clean_html_text(&cap[1]);
        }
    }

    // Isolate <body>...</body> if present
    let body = if let Ok(re_b) = Regex::new(r"(?is)<body[^>]*>(.*)</body>") {
        re_b.captures(&html)
            .map(|c| c[1].to_string())
            .unwrap_or_else(|| html.clone())
    } else {
        html.clone()
    };

    // Strip script/style blocks
    static STRIP_STYLE: OnceLock<Regex> = OnceLock::new();
    let cleaned_body = STRIP_STYLE
        .get_or_init(|| Regex::new(r"(?is)<(?:style|script)[^>]*>.*?</(?:style|script)>").unwrap())
        .replace_all(&body, "");

    // Convert <img src="X"> and numeric/fig <a href="X"> into [GRef:X] tokens
    static IMG_RE: OnceLock<Regex> = OnceLock::new();
    let with_imgs = IMG_RE
        .get_or_init(|| Regex::new(r#"(?is)<img\b[^>]*\bsrc\s*=\s*["']?([^"'\s>]+)["']?[^>]*>"#).unwrap())
        .replace_all(&cleaned_body, |caps: &regex::Captures| {
            let src = caps[1].trim();
            let id = src
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or(src)
                .split('.')
                .next()
                .unwrap_or(src);
            format!(" [GRef:{id}] ")
        });

    static A_GREF_RE: OnceLock<Regex> = OnceLock::new();
    let with_links = A_GREF_RE
        .get_or_init(|| {
            Regex::new(r#"(?is)<a\b[^>]*\bhref\s*=\s*["']?(\d+|fig[^"'\s>]+)["']?[^>]*>(.*?)</a>"#)
                .unwrap()
        })
        .replace_all(&with_imgs, |caps: &regex::Captures| {
            let href = caps[1].trim();
            let label = clean_html_text(&caps[2]);
            if label.is_empty() {
                format!(" [GRef:{href}] ")
            } else {
                format!(" {label} [GRef:{href}] ")
            }
        });

    static GREF_TOKEN_RE: OnceLock<Regex> = OnceLock::new();
    let gref_re = GREF_TOKEN_RE.get_or_init(|| Regex::new(r"(?i)\[GRef:([^\]]+)\]").unwrap());

    // Stream HTML block tags linearly (handles omitted closing tags cleanly, zero backreferences).
    let mut cur_tag = String::from("p");
    let mut cur_buf = String::new();
    let mut in_tr = false;
    let mut in_cell_tag: Option<String> = None;
    let mut row_cells: Vec<String> = Vec::new();
    let mut row_all_th = true;

    let flush_block = |tag: &mut String,
                       buf: &mut String,
                       title: &mut String,
                       blocks: &mut Vec<Value>,
                       all_grefs: &mut Vec<String>,
                       seen_grefs: &mut HashSet<String>| {
        let txt = collapse_inline_keep_newlines(&clean_html_text(buf));
        buf.clear();
        if txt.is_empty() {
            return;
        }
        for gc in gref_re.captures_iter(&txt) {
            let g = gc[1].trim().to_string();
            if seen_grefs.insert(g.clone()) {
                all_grefs.push(g);
            }
        }
        if let Some(lvl_ch) = tag.strip_prefix('h') {
            let lvl = lvl_ch.parse::<u64>().unwrap_or(2);
            if title.is_empty() && lvl <= 2 {
                *title = txt.clone();
            }
            blocks.push(json!({"tag": tag.as_str(), "type": "heading", "level": lvl, "text": txt}));
        } else if tag == "li" {
            blocks.push(json!({"tag": "li", "type": "list-item", "text": txt}));
        } else {
            blocks.push(json!({"tag": "p", "type": "para", "text": txt}));
        }
        *tag = String::from("p");
    };

    let finish_cell = |in_cell_tag: &mut Option<String>,
                       cur_buf: &mut String,
                       row_cells: &mut Vec<String>,
                       all_grefs: &mut Vec<String>,
                       seen_grefs: &mut HashSet<String>| {
        if in_cell_tag.take().is_some() {
            let txt = collapse_inline_keep_newlines(&clean_html_text(cur_buf));
            cur_buf.clear();
            for gc in gref_re.captures_iter(&txt) {
                let g = gc[1].trim().to_string();
                if seen_grefs.insert(g.clone()) {
                    all_grefs.push(g);
                }
            }
            row_cells.push(txt);
        }
    };

    let finish_row = |in_tr: &mut bool,
                      in_cell_tag: &mut Option<String>,
                      cur_buf: &mut String,
                      row_cells: &mut Vec<String>,
                      row_all_th: &mut bool,
                      blocks: &mut Vec<Value>,
                      all_grefs: &mut Vec<String>,
                      seen_grefs: &mut HashSet<String>| {
        finish_cell(in_cell_tag, cur_buf, row_cells, all_grefs, seen_grefs);
        if *in_tr {
            if !row_cells.is_empty() && row_cells.iter().any(|c| !c.is_empty()) {
                let btype = if *row_all_th { "table-header" } else { "table-row" };
                blocks.push(json!({
                    "tag": "tr",
                    "type": btype,
                    "cells": row_cells.clone(),
                    "text": row_cells.join("\t"),
                }));
            }
            row_cells.clear();
            *row_all_th = true;
            *in_tr = false;
        }
    };

    let bytes = with_links.as_bytes();
    let mut pos = 0usize;
    while pos < bytes.len() {
        if let Some(rel_lt) = bytes[pos..].iter().position(|&b| b == b'<') {
            if rel_lt > 0 {
                cur_buf.push_str(&with_links[pos..pos + rel_lt]);
            }
            let tag_start = pos + rel_lt;
            let Some(rel_gt) = bytes[tag_start..].iter().position(|&b| b == b'>') else {
                cur_buf.push_str(&with_links[tag_start..]);
                break;
            };
            let raw_tag = with_links[tag_start + 1..tag_start + rel_gt].trim();
            pos = tag_start + rel_gt + 1;

            if raw_tag.is_empty() || raw_tag.starts_with('!') || raw_tag.starts_with('?') {
                continue;
            }
            let is_end = raw_tag.starts_with('/');
            let name_part = raw_tag.trim_start_matches('/').trim_end_matches('/');
            let tname = name_part
                .split(|c: char| c.is_ascii_whitespace() || c == '/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();

            match (is_end, tname.as_str()) {
                (false, "br") => cur_buf.push('\n'),
                (false, "tr") => {
                    if in_tr {
                        finish_row(
                            &mut in_tr,
                            &mut in_cell_tag,
                            &mut cur_buf,
                            &mut row_cells,
                            &mut row_all_th,
                            &mut blocks,
                            &mut all_grefs,
                            &mut seen_grefs,
                        );
                    } else {
                        flush_block(&mut cur_tag, &mut cur_buf, &mut title, &mut blocks, &mut all_grefs, &mut seen_grefs);
                    }
                    in_tr = true;
                    row_all_th = true;
                    row_cells.clear();
                }
                (true, "tr") | (true, "table") => {
                    finish_row(
                        &mut in_tr,
                        &mut in_cell_tag,
                        &mut cur_buf,
                        &mut row_cells,
                        &mut row_all_th,
                        &mut blocks,
                        &mut all_grefs,
                        &mut seen_grefs,
                    );
                }
                (false, "td" | "th") => {
                    if !in_tr {
                        flush_block(&mut cur_tag, &mut cur_buf, &mut title, &mut blocks, &mut all_grefs, &mut seen_grefs);
                        in_tr = true;
                        row_all_th = true;
                    }
                    finish_cell(&mut in_cell_tag, &mut cur_buf, &mut row_cells, &mut all_grefs, &mut seen_grefs);
                    if tname == "td" {
                        row_all_th = false;
                    }
                    in_cell_tag = Some(tname);
                }
                (true, "td" | "th") => {
                    finish_cell(&mut in_cell_tag, &mut cur_buf, &mut row_cells, &mut all_grefs, &mut seen_grefs);
                }
                (false, "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" | "p") => {
                    if in_tr {
                        cur_buf.push('\n');
                    } else {
                        flush_block(&mut cur_tag, &mut cur_buf, &mut title, &mut blocks, &mut all_grefs, &mut seen_grefs);
                        cur_tag = tname;
                    }
                }
                (true, "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" | "p" | "ul" | "ol" | "div") => {
                    if in_tr {
                        cur_buf.push('\n');
                    } else {
                        flush_block(&mut cur_tag, &mut cur_buf, &mut title, &mut blocks, &mut all_grefs, &mut seen_grefs);
                    }
                }
                _ => {}
            }
        } else {
            cur_buf.push_str(&with_links[pos..]);
            break;
        }
    }
    if in_tr {
        finish_row(
            &mut in_tr,
            &mut in_cell_tag,
            &mut cur_buf,
            &mut row_cells,
            &mut row_all_th,
            &mut blocks,
            &mut all_grefs,
            &mut seen_grefs,
        );
    } else {
        flush_block(&mut cur_tag, &mut cur_buf, &mut title, &mut blocks, &mut all_grefs, &mut seen_grefs);
    }

    // Fallback for plain HTML without closing </p>/<li> tags
    if blocks.is_empty() {
        let plain = clean_html_text(&with_links);
        if !plain.is_empty() {
            for gc in gref_re.captures_iter(&plain) {
                let g = gc[1].trim().to_string();
                if seen_grefs.insert(g.clone()) {
                    all_grefs.push(g);
                }
            }
            blocks.push(json!({"tag": "p", "type": "para", "text": plain}));
        }
    }

    if title.is_empty() {
        title = key.to_string();
    }

    Some(DocView {
        key: key.to_string(),
        family: family.to_uppercase(),
        title,
        subtitle: family_system_name(family).to_string(),
        badges: Vec::new(),
        grefs: all_grefs.clone(),
        raw: json!({
            "kind": "htmldoc",
            "family": family.to_uppercase(),
            "doc": key,
            "grefs": all_grefs,
            "blocks": blocks,
        }),
    })
}

// ============================================================================
// 11. Binary BMP Embedded Hotspots + On-Demand Document Callout Legends
// ============================================================================

/// Parse BMP header size and any embedded 31-byte `<B10sI4i` hotspot records trailing
/// after the BMP payload inside a graphics `.IDF` chunk.
/// Returns `(image_byte_len, width, height, spots)`.
pub fn parse_graphic_hotspots(raw: &[u8]) -> (usize, f32, f32, Vec<ParsedSpot>) {
    if raw.len() < 26 || &raw[0..2] != b"BM" {
        return (raw.len(), 0.0, 0.0, Vec::new());
    }
    let bmp_len = u32::from_le_bytes([raw[2], raw[3], raw[4], raw[5]]) as usize;
    let width = i32::from_le_bytes([raw[18], raw[19], raw[20], raw[21]]).unsigned_abs() as f32;
    let height = i32::from_le_bytes([raw[22], raw[23], raw[24], raw[25]]).unsigned_abs() as f32;

    if bmp_len < 26 || bmp_len > raw.len() {
        return (raw.len(), width, height, Vec::new());
    }

    let tail = &raw[bmp_len..];
    if tail.is_empty() || tail.len() % 31 != 0 {
        return (bmp_len, width, height, Vec::new());
    }

    let mut spots = Vec::with_capacity(tail.len() / 31);
    for rec in tail.chunks_exact(31) {
        let n = (rec[0] as usize).min(10);
        let label: String = rec[1..1 + n].iter().map(|&b| b as char).collect();
        let spot_type = u32::from_le_bytes([rec[11], rec[12], rec[13], rec[14]]);
        let left = i32::from_le_bytes([rec[15], rec[16], rec[17], rec[18]]) as f32;
        let top = i32::from_le_bytes([rec[19], rec[20], rec[21], rec[22]]) as f32;
        let right = i32::from_le_bytes([rec[23], rec[24], rec[25], rec[26]]) as f32;
        let bottom = i32::from_le_bytes([rec[27], rec[28], rec[29], rec[30]]) as f32;
        if !label.is_empty() && right > left && bottom > top {
            spots.push(ParsedSpot {
                label,
                spot_type,
                left,
                top,
                right,
                bottom,
            });
        }
    }

    (bmp_len, width, height, spots)
}

/// Extract document-scoped callout legends for a specific `img_id` directly from a
/// diagnostic or wiring XML document chunk.
pub fn extract_doc_legends_for_img(
    family: &str,
    doc_key: &str,
    raw: &[u8],
    img_id: &str,
    spot_codes: &HashSet<String>,
) -> Vec<HotspotLegend> {
    let mut xml = decode_cp1252(raw);
    if !xml.contains(img_id) {
        return Vec::new();
    }
    if family == "AC" && doc_key.eq_ignore_ascii_case("SAA13AC") {
        xml = xml.replace("<GRef</GRef>>", "<GRef/>");
    } else if family == "ECL" && doc_key.eq_ignore_ascii_case("HYU8ECL") {
        xml = xml.replace("<DSH></ttdd1>", "<DSH/></ttdd1>");
    } else if family == "EM" && doc_key.eq_ignore_ascii_case("OPL2EM") {
        xml = xml.replace("<T/</GRef>", "<T/>");
    }

    let Some(root) = parse_xml_tree(&xml) else {
        return Vec::new();
    };
    let Some(main) = root.first_child("maintext") else {
        return Vec::new();
    };
    let nodes: Vec<&XmlNode> = main.child_elems().collect();

    // Collect circuit component key (tw2d1)
    let circuit: Vec<(&str, String, String)> = nodes
        .iter()
        .filter(|n| n.tag.starts_with("tw2d1"))
        .filter_map(|n| {
            let cells = legend_fields(n);
            if cells.len() >= 2 && !cells[0].is_empty() && !cells[1].is_empty() {
                Some((n.tag.as_str(), cells[0].clone(), cells[1].clone()))
            } else {
                None
            }
        })
        .collect();

    // Collect pinout rows (PO / ABS)
    let mut pins: Vec<(String, String)> = Vec::new();
    if matches!(family, "PO" | "ABS") {
        let mut prev_comp = String::new();
        for n in &nodes {
            let low = n.tag.to_lowercase();
            if low.starts_with("tw5h") || low.starts_with("tw6h") || low.starts_with("tw7h") {
                prev_comp.clear();
            }
            if low.starts_with("tw5d") || low.starts_with("tw6d") || low.starts_with("tw7d") {
                let cells = legend_fields(n);
                if cells.len() >= 2 {
                    if !cells[0].is_empty() {
                        prev_comp = cells[0].clone();
                    }
                    if !prev_comp.is_empty() && !cells[1].is_empty() {
                        let pin = cells[1].split_whitespace().next().unwrap_or("");
                        if !pin.is_empty() {
                            pins.push((pin.to_string(), format!("{prev_comp} [{}]", cells[1])));
                        }
                    }
                }
            }
        }
    }

    let mut legends = Vec::new();
    let mut srs_acc: Vec<(String, String)> = Vec::new();

    for (pos, node) in nodes.iter().enumerate() {
        let tag = node.tag.as_str();
        let hand = tag_hand(tag);
        if family == "SRS" {
            if tag.starts_with("txhd") {
                srs_acc.clear();
            }
            if tag == "lkno" {
                if pos > 0 && nodes[pos - 1].tag.starts_with("txk1h") {
                    srs_acc.clear();
                }
                let cells = legend_fields(node);
                if let (Some(id), Some(txt)) = (node.attr("ID"), cells.first()) {
                    srs_acc.push((id.to_string(), txt.clone()));
                }
            }
        }

        let mut grefs = Vec::new();
        node.iter_descendants("GRef", &mut grefs);
        for g in grefs {
            let raw_g = g.all_text();
            let clean_g = raw_g.trim().trim_start_matches("cd");
            if clean_g != img_id {
                continue;
            }

            let pairs: Vec<(String, String)> =
                if tag.starts_with("txhd6wd") || (family == "WD" && tag == "txhd6") {
                    circuit
                        .iter()
                        .filter(|(t, _, _)| hand_compatible(t, hand))
                        .map(|(_, k, v)| (k.clone(), v.clone()))
                        .collect()
                } else if family == "SRS" && tag.starts_with("txk1h") {
                    srs_acc.clone()
                } else if (family == "PO" && tag == "txhd6a")
                    || (family == "ABS" && tag == "txhd5a")
                {
                    pins.clone()
                } else if tag.starts_with("txhd6b")
                    || (matches!(family, "ECL" | "AC")
                        && (tag.starts_with("txhd3") || tag.starts_with("txhd2")))
                {
                    collect_layout_rows(&nodes, pos, hand, family)
                } else if !circuit.is_empty() {
                    circuit
                        .iter()
                        .map(|(_, k, v)| (k.clone(), v.clone()))
                        .collect()
                } else {
                    Vec::new()
                };

            let mut labels: HashMap<String, Vec<String>> = HashMap::new();
            for (code, txt) in pairs {
                if code.is_empty() || txt.is_empty() {
                    continue;
                }
                if spot_codes.is_empty() || spot_codes.contains(&code) {
                    let entry = labels.entry(code).or_default();
                    if !entry.contains(&txt) {
                        entry.push(txt);
                    }
                }
            }

            if !labels.is_empty() {
                let heading = legend_fields(node).into_iter().next().unwrap_or_default();
                legends.push(HotspotLegend {
                    doc: format!("{family}/{doc_key}"),
                    heading,
                    labels,
                });
            }
        }
    }

    legends
}

fn collect_layout_rows(
    nodes: &[&XmlNode],
    pos: usize,
    hand: &str,
    family: &str,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut started = false;
    for node in &nodes[pos + 1..] {
        let tag = node.tag.as_str();
        let mut grefs = Vec::new();
        node.iter_descendants("GRef", &mut grefs);
        if !grefs.is_empty() && (started || (!tag.starts_with("txhd6b") && !tag.starts_with("txhd3"))) {
            break;
        }
        if tag.starts_with("txk1h")
            || tag.starts_with("txhd2")
            || tag.starts_with("txhd1")
            || tag.starts_with("tw2h")
        {
            break;
        }
        if tag.starts_with("txhd3") && family == "ECL" && grefs.is_empty() {
            break;
        }
        let is_loc = tag.starts_with("txk11") || tag.starts_with("txk12");
        let is_tbl = matches!(family, "AC" | "ECL") && tag.starts_with("ttdd1");
        if !is_loc && !is_tbl {
            continue;
        }
        started = true;
        if !hand_compatible(tag, hand) {
            continue;
        }
        let cells = legend_fields(node);
        if cells.len() < 2 || cells[0].is_empty() || matches!(cells[1].as_str(), "" | "-" | "–") {
            continue;
        }
        let label = if is_tbl {
            cells[0].split_whitespace().next().unwrap_or("").to_string()
        } else {
            cells[0].clone()
        };
        let desc = if cells[0] != label {
            format!("{} [{}]", cells[1], cells[0])
        } else {
            cells[1].clone()
        };
        out.push((label, desc));
    }
    out
}

fn legend_fields(node: &XmlNode) -> Vec<String> {
    let mut cols = vec![String::new()];
    for c in &node.children {
        match c {
            XmlChild::Text(t) => cols.last_mut().unwrap().push_str(t),
            XmlChild::Elem(e) => match e.tag.as_str() {
                "T" => cols.push(String::new()),
                "arr" => cols.last_mut().unwrap().push('→'),
                "com" => cols.last_mut().unwrap().push_str(", "),
                "dsh" => cols.last_mut().unwrap().push_str(" - "),
                "DSH" => cols.last_mut().unwrap().push('-'),
                "slh" => cols.last_mut().unwrap().push('/'),
                _ => {}
            },
        }
    }
    cols.into_iter().map(|s| collapse_spaces(&s)).collect()
}

fn tag_hand(tag: &str) -> &str {
    if (tag.ends_with("LH") || tag.ends_with("RH")) && !tag.ends_with("RHLH") {
        &tag[tag.len() - 2..]
    } else {
        ""
    }
}

fn hand_compatible(tag: &str, hand: &str) -> bool {
    let s = tag_hand(tag);
    hand.is_empty() || s.is_empty() || s == hand
}

// ============================================================================
// Shared inline XML / HTML helpers & category maps
// ============================================================================

fn render_inline_cells(node: &XmlNode) -> (Vec<String>, Vec<String>) {
    let mut buf = String::new();
    let mut grefs = Vec::new();
    render_inline_rec(node, &mut buf, &mut grefs);
    let cells: Vec<String> = buf.split('\t').map(collapse_spaces).collect();
    (cells, grefs)
}

fn render_inline_rec(node: &XmlNode, out: &mut String, grefs: &mut Vec<String>) {
    for c in &node.children {
        match c {
            XmlChild::Text(t) => out.push_str(t),
            XmlChild::Elem(e) => match e.tag.as_str() {
                "T" => out.push('\t'),
                "GRef" | "GREF" => {
                    let inner = e.all_text();
                    let t = inner.trim();
                    if !t.is_empty() {
                        grefs.push(t.to_string());
                        out.push_str(&format!(" [GRef:{t}] "));
                    }
                }
                "g" => {
                    let inner = e.all_text();
                    let t = inner.trim();
                    if !t.is_empty() {
                        out.push_str(&format!(" [Fig.{t}] "));
                    }
                }
                "wav" => {
                    let inner = e.all_text();
                    out.push_str(&format!("[wav:{}]", inner.trim()));
                }
                "arr" => out.push('→'),
                "ast" => out.push('*'),
                "com" => out.push_str(", "),
                "dsh" => out.push_str(" - "),
                "DSH" => out.push('-'),
                "inf" => out.push('∞'),
                "mic" => out.push('µ'),
                "ohm" => out.push('Ω'),
                "deg" => out.push('°'),
                "thq" => out.push_str(" 3/4 "),
                "pos" => out.push_str(" + "),
                "neg" => out.push_str(" - "),
                "new" => out.push('\n'),
                "dtd" => out.push_str(" [target] "),
                "up1" => out.push_str("[1]"),
                "up2" => out.push_str("[2]"),
                "NoCell" => {}
                _ => render_inline_rec(e, out, grefs),
            },
        }
    }
}

fn strip_handed_suffix(mut tag: &str) -> &str {
    loop {
        if let Some(s) = tag
            .strip_suffix("LH")
            .or_else(|| tag.strip_suffix("RH"))
            .or_else(|| tag.strip_suffix("FB"))
        {
            tag = s;
        } else {
            return tag;
        }
    }
}

fn heading_level(base: &str) -> Option<u64> {
    let rest = base.strip_prefix("txhd")?;
    let d = rest.chars().next()?.to_digit(10)?;
    Some(d as u64)
}

fn is_table_header_tag(base: &str) -> bool {
    if matches!(base, "txhd7" | "tbhd3" | "ttdh1" | "ttdh2" | "ttdh3" | "tw2h1" | "tw2h2") {
        return true;
    }
    let b = base.as_bytes();
    b.len() == 5
        && b[0] == b't'
        && matches!(b[1], b'f' | b'w')
        && b[2].is_ascii_digit()
        && b[3] == b'h'
        && b[4].is_ascii_digit()
}

fn is_table_row_tag(base: &str) -> bool {
    if matches!(base, "txhd8" | "tbhd2" | "ttdd1" | "ttdd2" | "tw2d1") {
        return true;
    }
    let b = base.as_bytes();
    b.len() == 5
        && b[0] == b't'
        && matches!(b[1], b'f' | b'w')
        && b[2].is_ascii_digit()
        && matches!(b[3], b'd' | b'D')
        && b[4].is_ascii_digit()
}

pub fn family_system_name(family: &str) -> &'static str {
    match family.to_uppercase().as_str() {
        "ABS" => tr!("Anti-lock braking system"),
        "AC" => tr!("Air conditioning"),
        "ECL" => tr!("Electrical component locations"),
        "KP" => tr!("Key operation and programming"),
        "PO" => tr!("ECM pinouts and test values"),
        "SD" => tr!("SRS self-diagnosis"),
        "SI" => tr!("Service interval indicator"),
        "SL" => tr!("Engine management layout"),
        "SRS" => tr!("Airbags and restraints"),
        "WD" => tr!("Wiring diagrams"),
        "DIAPRESS" => tr!("AC pressure diagnosis"),
        "EM" | "EMTS" | "EMGEN" => tr!("Engine management"),
        "BD" => tr!("Battery disconnection & reconnection"),
        "EPB" => tr!("Electric parking brake"),
        "GUIDEDDIAG" => tr!("Guided diagnostics"),
        "SGSUM" => tr!("Service summary sheets"),
        "TPMS" => tr!("Tyre pressure monitoring system"),
        "WANOTES" => tr!("Wheel alignment notes"),
        "WDCDHLP" => tr!("Wiring diagram help & DIN 72552"),
        "WLS" => tr!("Dashboard warning symbols"),
        _ => tr!("Workshop reference"),
    }
}

fn get_attr(e: &BytesStart<'_>, name: &str) -> Option<String> {
    for attr in e.attributes().flatten() {
        if attr.key.as_ref() == name {
            return attr
                .normalized_value(XmlVersion::default())
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
        }
    }
    None
}

fn op_ref_sort_key(op_ref: &str) -> Vec<u32> {
    let parts: Vec<u32> = op_ref
        .split('.')
        .filter_map(|p| p.parse::<u32>().ok())
        .collect();
    if parts.is_empty() {
        vec![999_999]
    } else {
        parts
    }
}

fn clean_html_text(raw: &str) -> String {
    let mut no_tags = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => no_tags.push(ch),
            _ => {}
        }
    }
    let decoded = no_tags
        .replace("&nbsp;", " ")
        .replace("&#160;", " ")
        .replace("&amp;", "&")
        .replace("&#38;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#8734;", "∞")
        .replace("&deg;", "°")
        .replace("&#176;", "°")
        .replace("&plusmn;", "±")
        .replace('\u{2014}', "-");
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn classify_service_illustration(cat: &str) -> Option<(IllustrationGroup, &'static str)> {
    match cat {
        "SB" => Some((IllustrationGroup::SerpentineBelt, tr!("Serpentine belt routing"))),
        "PF" => Some((IllustrationGroup::CabinFilter, tr!("Cabin / pollen filter"))),
        "JP" => Some((IllustrationGroup::JackingPoints, tr!("Jacking points"))),
        "ACSC" => Some((IllustrationGroup::AcConnectors, tr!("AC service connectors"))),
        "GF" => Some((IllustrationGroup::DrainRefill, tr!("Manual transmission"))),
        "GFAT" => Some((IllustrationGroup::DrainRefill, tr!("Automatic transmission"))),
        "DFAT" => Some((IllustrationGroup::DrainRefill, tr!("AT final drive / differential"))),
        "FA" => Some((IllustrationGroup::DrainRefill, tr!("Front axle / differential"))),
        "RA" => Some((IllustrationGroup::DrainRefill, tr!("Rear axle / differential"))),
        "TF" => Some((IllustrationGroup::DrainRefill, tr!("Transfer box"))),
        "ASMT1" | "ASMT2" | "ASMT3" | "ASMT4" => {
            Some((IllustrationGroup::DrainRefill, tr!("Automated manual transmission")))
        }
        "DPFtank1" | "DPFtank2" => Some((IllustrationGroup::DrainRefill, tr!("DPF additive tank"))),
        "SCRtank1" | "SCRtank2" | "SCRtank3" => {
            Some((IllustrationGroup::DrainRefill, tr!("AdBlue / SCR tank")))
        }
        "VIN" | "VINPKK" => Some((
            IllustrationGroup::VehicleIdAndOther,
            tr!("Vehicle identification / VIN plate"),
        )),
        "CYLH" => Some((
            IllustrationGroup::VehicleIdAndOther,
            tr!("Cylinder head tightening sequence"),
        )),
        "DTCDLC" => Some((
            IllustrationGroup::VehicleIdAndOther,
            tr!("Diagnostic link connector (OBD)"),
        )),
        "BDLOC1" | "BDLOC2" | "BDLOC3" | "BDLOC4" => {
            Some((IllustrationGroup::VehicleIdAndOther, tr!("Battery location")))
        }
        "CABT" => Some((IllustrationGroup::VehicleIdAndOther, tr!("Cab tilt"))),
        _ => None,
    }
}

fn classify_module_graphic(cat: &str) -> Option<(&'static str, &'static str)> {
    match cat {
        "ECLF" => Some(("ecl", tr!("Fuse boxes & relay plates"))),
        "ECLG" => Some(("ecl", tr!("Earth / ground points"))),
        "EMCD" => Some(("em", tr!("Engine management wiring diagram"))),
        "EMEB" => Some(("em", tr!("Engine management control module / fuses"))),
        "ABSD" => Some(("abs", tr!("ABS wiring diagram"))),
        "ABSL" => Some(("abs", tr!("ABS component locations"))),
        "ABDL" => Some(("srs", tr!("Airbag / SRS component locations"))),
        "ACCD" => Some(("ac", tr!("Air conditioning wiring diagram"))),
        "ACEB" => Some(("ac", tr!("Air conditioning fuses & relays"))),
        "ACF" => Some(("ac", tr!("Air conditioning component locations"))),
        "ACSC" => Some(("ac", tr!("AC service connectors"))),
        "DTCDLC" => Some(("dtcdocs", tr!("Diagnostic link connector (OBD)"))),
        "DTCABSDLC" => Some(("dtcdocs", tr!("ABS diagnostic connector"))),
        "DTCIMDLC" => Some(("dtcdocs", tr!("Immobilizer diagnostic connector"))),
        "DTCTRANSDLC" => Some(("dtcdocs", tr!("Transmission diagnostic connector"))),
        "BDLOC1" | "BDLOC2" | "BDLOC3" | "BDLOC4" => Some(("bd", tr!("Battery location"))),
        "WDAC" => Some(("wd", tr!("WD: Air conditioning"))),
        "WDAT" => Some(("wd", tr!("WD: Automatic transmission"))),
        "WDBCM" => Some(("wd", tr!("WD: Body control module (BCM)"))),
        "WDCAN" => Some(("wd", tr!("WD: CAN / Data bus network"))),
        "WDCL" => Some(("wd", tr!("WD: Central locking"))),
        "WDCOMM" => Some(("wd", tr!("WD: Communications / Multiplex"))),
        "WDCS" => Some(("wd", tr!("WD: Charging & starting"))),
        "WDDLC" => Some(("wd", tr!("WD: Diagnostic connector"))),
        "WDEC" => Some(("wd", tr!("WD: Engine cooling fan"))),
        "WDEL" => Some(("wd", tr!("WD: Exterior lighting"))),
        "WDEP" => Some(("wd", tr!("WD: Electric windows"))),
        "WDEPB" => Some(("wd", tr!("WD: Electric parking brake"))),
        "WDEPS" => Some(("wd", tr!("WD: Electric power steering"))),
        "WDFI" => Some(("wd", tr!("WD: Fuel injection / Engine"))),
        "WDH" => Some(("wd", tr!("WD: Horn"))),
        "WDHS" => Some(("wd", tr!("WD: Heated screens / mirrors"))),
        "WDICE" => Some(("wd", tr!("WD: Audio / Infotainment"))),
        "WDIL" => Some(("wd", tr!("WD: Interior lighting"))),
        "WDM" => Some(("wd", tr!("WD: Electric mirrors"))),
        "WDMT" => Some(("wd", tr!("WD: Manual / ASM transmission"))),
        "WDNAV" => Some(("wd", tr!("WD: Navigation"))),
        "WDPD" => Some(("wd", tr!("WD: Power distribution / Fuses"))),
        "WDPH" => Some(("wd", tr!("WD: Parking aid / Park distance"))),
        "WDR" => Some(("wd", tr!("WD: Roof / Convertible top"))),
        "WDSC" => Some(("wd", tr!("WD: Cruise control"))),
        "WDSR" => Some(("wd", tr!("WD: Sunroof"))),
        "WDSS" => Some(("wd", tr!("WD: Heated seats"))),
        "WDVAN" => Some(("wd", tr!("WD: Vehicle / Van auxiliary"))),
        "WDW" => Some(("wd", tr!("WD: Wipers & washers"))),
        "WDWS" => Some(("wd", tr!("WD: Warning / Instrument cluster"))),
        _ => None,
    }
}
