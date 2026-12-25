//! Réglages de l'IDE et espaces de travail, rangés dans %APPDATA%\FeBe\UIdeCraft.

use crate::workspace::Layout;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub fn config_dir() -> PathBuf {
    if let Some(a) = std::env::var_os("APPDATA") {
        return PathBuf::from(a).join("FeBe").join("UIdeCraft");
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    home.join(".config").join("FeBe").join("UIdeCraft")
}

pub fn workspaces_dir() -> PathBuf {
    config_dir().join("espaces")
}

fn settings_path() -> PathBuf {
    config_dir().join("reglages.ron")
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    // Général
    pub dark: bool,
    pub restore_workspace: bool,
    pub reopen_last: bool,
    pub default_author: String,
    // Concepteur
    pub grid: f32,
    pub snap: bool,
    pub show_grid: bool,
    pub keep_tool: bool,
    /// Palette en accordéon : un seul onglet de composants ouvert à la fois.
    pub palette_accordion: bool,
    /// Onglet de palette ouvert (mode accordéon).
    pub palette_open: String,
    pub dblclick_event: bool,
    // Génération
    pub runtime_dep: String,
    pub open_folder_after_gen: bool,
    // Journal
    pub log_max: usize,
    // État
    pub recent: Vec<PathBuf>,
    pub workspace: String,
    pub layout: Layout,
    // Ruban (onglet actif, replié)
    pub ribbon: uidecraft_runtime::ribbon::RibbonState,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            dark: true,
            restore_workspace: true,
            reopen_last: true,
            default_author: String::new(),
            grid: 8.0,
            snap: true,
            show_grid: true,
            keep_tool: false,
            palette_accordion: true,
            palette_open: "Standard".into(),
            dblclick_event: true,
            runtime_dep: String::new(),
            open_folder_after_gen: false,
            log_max: 2000,
            recent: Vec::new(),
            workspace: "Défaut".into(),
            layout: Layout::default(),
            ribbon: Default::default(),
        }
    }
}

fn pretty() -> ron::ser::PrettyConfig {
    ron::ser::PrettyConfig::new().indentor("  ".to_owned()).struct_names(false).depth_limit(16)
}

impl Settings {
    pub fn load() -> Self {
        std::fs::read_to_string(settings_path()).ok().and_then(|s| ron::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        std::fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;
        let s = ron::ser::to_string_pretty(self, pretty()).map_err(|e| e.to_string())?;
        std::fs::write(settings_path(), s).map_err(|e| e.to_string())
    }

    /// Dépendance runtime effective (Options, sinon le runtime trouvé automatiquement).
    pub fn effective_runtime_dep(&self) -> String {
        if self.runtime_dep.trim().is_empty() { uidecraft_codegen::default_runtime_dep() } else { self.runtime_dep.clone() }
    }

    pub fn push_recent(&mut self, p: &Path) {
        self.recent.retain(|x| x != p);
        self.recent.insert(0, p.to_path_buf());
        self.recent.truncate(10);
    }
}

// ------------------------------------------------------------------ espaces de travail

fn ws_file(name: &str) -> PathBuf {
    let safe: String = name.chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' }).collect();
    workspaces_dir().join(format!("{safe}.ron"))
}

/// Noms des espaces enregistrés (le « Défaut » intégré en premier).
pub fn workspace_names() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(workspaces_dir())
        .map(|rd| {
            rd.filter_map(Result::ok)
                .filter_map(|e| {
                    let p = e.path();
                    (p.extension().is_some_and(|x| x == "ron"))
                        .then(|| ron::from_str::<NamedLayout>(&std::fs::read_to_string(&p).ok()?).ok().map(|n| n.name))?
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v.retain(|n| n != "Défaut");
    v.insert(0, "Défaut".into());
    v
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct NamedLayout {
    name: String,
    layout: Layout,
}

pub fn load_workspace(name: &str) -> Option<Layout> {
    if name == "Défaut" && !ws_file(name).exists() {
        return Some(Layout::default());
    }
    let s = std::fs::read_to_string(ws_file(name)).ok()?;
    ron::from_str::<NamedLayout>(&s).ok().map(|n| n.layout)
}

pub fn save_workspace(name: &str, layout: &Layout) -> Result<(), String> {
    std::fs::create_dir_all(workspaces_dir()).map_err(|e| e.to_string())?;
    let s = ron::ser::to_string_pretty(&NamedLayout { name: name.to_owned(), layout: layout.clone() }, pretty()).map_err(|e| e.to_string())?;
    std::fs::write(ws_file(name), s).map_err(|e| e.to_string())
}

pub fn delete_workspace(name: &str) -> Result<(), String> {
    std::fs::remove_file(ws_file(name)).map_err(|e| e.to_string())
}

// ------------------------------------------------------------------ export / import

#[derive(Serialize, Deserialize)]
struct Export {
    application: String,
    version: String,
    settings: Settings,
    workspaces: BTreeMap<String, Layout>,
}

pub fn export_to(p: &Path, settings: &Settings) -> Result<(), String> {
    let workspaces = workspace_names().into_iter().filter_map(|n| load_workspace(&n).map(|l| (n, l))).collect();
    let e = Export { application: "UIdeCraft".into(), version: env!("CARGO_PKG_VERSION").into(), settings: settings.clone(), workspaces };
    let s = ron::ser::to_string_pretty(&e, pretty()).map_err(|e| e.to_string())?;
    std::fs::write(p, s).map_err(|e| e.to_string())
}

/// Importe un fichier exporté : renvoie les réglages ; les espaces de travail sont réécrits.
pub fn import_from(p: &Path) -> Result<Settings, String> {
    let s = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
    let e: Export = ron::from_str(&s).map_err(|e| format!("fichier illisible : {e}"))?;
    if e.application != "UIdeCraft" {
        return Err("ce n'est pas une configuration UIdeCraft".into());
    }
    for (n, l) in &e.workspaces {
        save_workspace(n, l)?;
    }
    Ok(e.settings)
}
