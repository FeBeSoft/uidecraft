//! Fichier projet `.uideproj` (équivalent du .dpr / .dof de Delphi), en RON.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use uidecraft_codegen::ProjectInfo;
use uidecraft_runtime::model::{Form, snake_case};

pub const EXT: &str = "uideproj";

fn yes() -> bool {
    true
}
fn v1() -> u32 {
    1
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Project {
    #[serde(default = "v1")]
    pub format: u32,
    /// Nom du paquet Cargo et de l'exe.
    pub package: String,
    /// Nom du produit (ressources Windows).
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub copyright: String,
    /// Icône .ico, relative au dossier du projet.
    #[serde(default)]
    pub icon: String,
    /// Fiche principale, relative au dossier du projet (ex. `forms/main_form.form`).
    pub main_form: String,
    /// Toutes les fiches du projet.
    #[serde(default)]
    pub forms: Vec<String>,
    /// Dépendance au runtime ; vide = celle des Options.
    #[serde(default)]
    pub runtime_dep: String,
    /// Console visible en mode debug.
    #[serde(default = "yes")]
    pub console_debug: bool,
    /// « Compiler et lancer » en mode release.
    #[serde(default)]
    pub release: bool,
}

impl Project {
    pub fn new(dir: &Path, form: &Form, author: &str) -> Self {
        let main = format!("forms/{}.form", snake_case(&form.name));
        // année en cours (à un jour près le 31 décembre, sans dépendance de dates)
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let year = 1970 + secs / 31_556_952;
        Self {
            format: 1,
            package: uidecraft_codegen::package_name(dir),
            title: form.caption.clone(),
            description: String::new(),
            version: "0.1.0".into(),
            author: author.to_owned(),
            copyright: if author.is_empty() { String::new() } else { format!("© {year} {author}") },
            icon: String::new(),
            main_form: main.clone(),
            forms: vec![main],
            runtime_dep: String::new(),
            console_debug: true,
            release: false,
        }
    }

    pub fn file_in(&self, dir: &Path) -> PathBuf {
        dir.join(format!("{}.{EXT}", self.package))
    }

    pub fn load(p: &Path) -> Result<Self, String> {
        let s = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
        ron::from_str(&s).map_err(|e| e.to_string())
    }

    pub fn save(&self, p: &Path) -> Result<(), String> {
        let cfg = ron::ser::PrettyConfig::new().indentor("  ".to_owned()).struct_names(false);
        let s = ron::ser::to_string_pretty(self, cfg).map_err(|e| e.to_string())?;
        std::fs::write(p, s).map_err(|e| e.to_string())
    }

    /// Informations pour le générateur ; `default_dep` = dépendance des Options.
    pub fn info(&self, default_dep: &str) -> ProjectInfo {
        ProjectInfo {
            package: self.package.clone(),
            version: self.version.clone(),
            authors: if self.author.is_empty() { Vec::new() } else { vec![self.author.clone()] },
            description: self.description.clone(),
            title: self.title.clone(),
            copyright: self.copyright.clone(),
            icon: self.icon.clone(),
            console_debug: self.console_debug,
            runtime_dep: if self.runtime_dep.trim().is_empty() { default_dep.to_owned() } else { self.runtime_dep.clone() },
        }
    }
}

/// Cherche le fichier projet d'une fiche : `<projet>/forms/x.form` -> `<projet>/*.uideproj`.
pub fn find_for_form(form_path: &Path) -> Option<PathBuf> {
    let forms = form_path.parent()?;
    let dir = if forms.file_name().is_some_and(|n| n == "forms") { forms.parent()? } else { forms };
    std::fs::read_dir(dir).ok()?.filter_map(Result::ok).map(|e| e.path()).find(|p| p.extension().is_some_and(|e| e == EXT))
}

/// Version x.y.z valide ?
pub fn valid_version(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}
