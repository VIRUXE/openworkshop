use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppTheme {
    #[default]
    #[serde(alias = "ClassicAutoData")]
    ClassicWorkshop,
    WorkshopDark,
}

pub const CURRENT_CONFIG_VERSION: u32 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub config_version: u32,
    /// Path to the AutoData installation directory containing `COMMON/`, `ENG/`, and `GRAPHICS/` `.IDF` files.
    #[serde(default, alias = "data_root")]
    pub autodata_dir: Option<PathBuf>,
    /// Optional custom `.IDF` Blowfish key (either raw passphrase hashed with SHA-1, or 40-char hex SHA-1 digest).
    #[serde(default)]
    pub archive_key: Option<String>,
    #[serde(default)]
    pub theme: AppTheme,
    #[serde(default)]
    pub language: Option<crate::pt_pt::Language>,
    #[serde(default = "default_ui_scale")]
    pub ui_scale: f32,
    #[serde(default)]
    pub borderless_fullscreen: bool,
    #[serde(default = "default_hourly_rate")]
    pub hourly_rate: f64,
    #[serde(default = "default_currency")]
    pub currency_symbol: String,
    #[serde(default)]
    pub recent_mids: Vec<String>,
}

fn default_ui_scale() -> f32 {
    1.0
}

fn default_hourly_rate() -> f64 {
    65.0
}

fn default_currency() -> String {
    "€".to_string()
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            config_version: CURRENT_CONFIG_VERSION,
            autodata_dir: None,
            archive_key: None,
            theme: AppTheme::ClassicWorkshop,
            language: None,
            ui_scale: 1.0,
            borderless_fullscreen: false,
            hourly_rate: 65.0,
            currency_symbol: "€".to_string(),
            recent_mids: Vec::new(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("dev", "openworkshop", "openworkshop")
            .map(|d| d.config_dir().join("config.json"))
    }

    pub fn load() -> Self {
        if let Some(path) = Self::config_path() {
            if let Ok(text) = fs::read_to_string(&path) {
                if let Ok(mut cfg) = serde_json::from_str::<Self>(&text) {
                    if cfg.config_version < CURRENT_CONFIG_VERSION {
                        cfg.config_version = CURRENT_CONFIG_VERSION;
                        cfg.save();
                    }
                    return cfg;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = fs::write(path, json);
            }
        }
    }

    pub fn record_recent_mid(&mut self, mid: &str) {
        self.recent_mids.retain(|m| m != mid);
        self.recent_mids.insert(0, mid.to_string());
        self.recent_mids.truncate(20);
        self.save();
    }
}

/// Resolve the AutoData `.IDF` directory across platforms.
/// Priority: CLI `--autodata-dir` -> env `AUTODATA_DIR` -> saved `config.json` -> CWD & exe ancestors.
pub fn resolve_autodata_dir(cli_override: Option<PathBuf>, cfg: &AppConfig) -> PathBuf {
    let mut seeds: Vec<PathBuf> = Vec::new();
    if let Some(p) = cli_override {
        seeds.push(p);
    }
    if let Ok(env_p) = std::env::var("AUTODATA_DIR") {
        if !env_p.trim().is_empty() {
            seeds.push(PathBuf::from(env_p));
        }
    }
    if let Some(saved) = &cfg.autodata_dir {
        seeds.push(saved.clone());
    }
    if let Ok(cwd) = std::env::current_dir() {
        seeds.push(cwd.clone());
        if let Some(parent) = cwd.parent() {
            seeds.push(parent.to_path_buf());
        }
        if let Some(gp) = cwd.parent().and_then(|p| p.parent()) {
            seeds.push(gp.to_path_buf());
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut cur = exe.parent();
        for _ in 0..5 {
            if let Some(dir) = cur {
                seeds.push(dir.to_path_buf());
                cur = dir.parent();
            }
        }
    }

    // Standard installation locations as final fallback
    #[cfg(target_os = "windows")]
    {
        seeds.push(PathBuf::from(r"C:\ADCDA2"));
        seeds.push(PathBuf::from(r"C:\Program Files (x86)\ADCDA2"));
        seeds.push(PathBuf::from(r"C:\Program Files\ADCDA2"));
    }

    for seed in &seeds {
        if let Some(resolved) = find_idf_root(seed) {
            return resolved;
        }
    }

    seeds.into_iter().next().unwrap_or_else(|| PathBuf::from("."))
}

/// Given a user-supplied or discovered folder, locate the exact directory that holds
/// `COMMON/MIDS.IDF` and `COMMON/MIDLINKS.IDF` (supports pointing directly at `ADCDA2/`
/// or at a parent directory containing `ADCDA2/` or `autodata/ADCDA2/`).
pub fn find_idf_root(dir: &Path) -> Option<PathBuf> {
    let candidates = [
        dir.to_path_buf(),
        dir.join("ADCDA2"),
        dir.join("autodata").join("ADCDA2"),
    ];
    for c in candidates {
        if is_valid_autodata_dir(&c) {
            return Some(c);
        }
    }
    None
}

pub fn is_valid_autodata_dir(dir: &Path) -> bool {
    find_ci_file(dir, "COMMON", "MIDS.IDF").is_some()
        && find_ci_file(dir, "COMMON", "MIDLINKS.IDF").is_some()
}

/// Case-insensitive lookup for `<root>/<subdir>/<filename>` so Linux/macOS work with
/// any casing of `COMMON/`, `ENG/`, `GRAPHICS/`, and `.IDF` filenames.
pub fn find_ci_file(root: &Path, subdir: &str, filename: &str) -> Option<PathBuf> {
    let direct = root.join(subdir).join(filename);
    if direct.is_file() {
        return Some(direct);
    }
    let sub_dir = find_ci_child(root, subdir)?;
    find_ci_child(&sub_dir, filename).filter(|p| p.is_file())
}

fn find_ci_child(parent: &Path, target: &str) -> Option<PathBuf> {
    let direct = parent.join(target);
    if direct.exists() {
        return Some(direct);
    }
    let rd = fs::read_dir(parent).ok()?;
    for entry in rd.flatten() {
        if entry.file_name().to_string_lossy().eq_ignore_ascii_case(target) {
            return Some(entry.path());
        }
    }
    None
}

/// Prefer the configured language, then English, then another language
/// containing `SCRIPT.IDF` or `TDNOTES.IDF`.
pub fn detect_language_subdir(root: &Path) -> String {
    detect_language_for(root, crate::pt_pt::current())
}

fn detect_language_for(root: &Path, language: crate::pt_pt::Language) -> String {
    if language == crate::pt_pt::Language::Portuguese {
        for lang in ["PT-PT", "PTG", "POR", "PT", "PRT"] {
            if find_ci_file(root, lang, "SCRIPT.IDF").is_some() {
                return lang.to_owned();
            }
        }
    }
    if find_ci_file(root, "ENG", "SCRIPT.IDF").is_some()
        || find_ci_file(root, "ENG", "TDNOTES.IDF").is_some()
    {
        return "ENG".to_string();
    }
    if let Ok(rd) = fs::read_dir(root) {
        let mut dirs: Vec<String> = rd
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| !n.eq_ignore_ascii_case("COMMON") && !n.eq_ignore_ascii_case("GRAPHICS"))
            .collect();
        dirs.sort();
        for name in dirs {
            if find_ci_file(root, &name, "SCRIPT.IDF").is_some()
                || find_ci_file(root, &name, "TDNOTES.IDF").is_some()
            {
                return name;
            }
        }
    }
    "ENG".to_string()
}

/// Parse `ProductCode` and `VersionNo` from `COMMON/VERINFO.DAT` if present.
pub fn read_verinfo(root: &Path) -> Option<(String, String)> {
    let path = find_ci_file(root, "COMMON", "VERINFO.DAT")?;
    let raw = fs::read(path).ok()?;
    let text = String::from_utf8_lossy(&raw);
    let mut product = String::new();
    let mut version = String::new();
    for line in text.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("ProductCode=") {
            product = rest.trim().to_string();
        } else if let Some(rest) = l.strip_prefix("VersionNo=") {
            version = rest.trim().to_string();
        }
    }
    if product.is_empty() && version.is_empty() {
        None
    } else {
        Some((product, version))
    }
}

#[test]
fn prefers_portuguese_when_available() {
    let root = std::env::temp_dir().join(format!("ow-lang-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for lang in ["ENG", "POR", "PT-PT"] {
        let dir = root.join(lang);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("script.idf"), []).unwrap();
        use crate::pt_pt::Language;
        assert_eq!(detect_language_for(&root, Language::Portuguese), lang);
        assert_eq!(detect_language_for(&root, Language::English), "ENG");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn language_defaults_to_system_and_persists_override() {
    use crate::pt_pt::Language;
    assert_eq!(AppConfig::default().language, None);
    let mut cfg: AppConfig = serde_json::from_str("{}").unwrap();
    assert_eq!(cfg.language, None);
    cfg.language = Some(Language::Portuguese);
    let saved = serde_json::to_string(&cfg).unwrap();
    assert_eq!(serde_json::from_str::<AppConfig>(&saved).unwrap().language, Some(Language::Portuguese));
}
