//! Composants perso déclarés dans des fichiers `.toml` (équivalent des paquets Delphi).
//!
//! ```toml
//! [[composant]]
//! type = "Oscilloscope"
//! categorie = "Perso"
//! description = "Trace de signaux"
//! largeur = 220
//! hauteur = 120
//! couleur = "#3B82F6"
//! conteneur = false
//! evenements = ["OnClick", "OnTrigger"]
//!
//! [composant.proprietes]
//! Caption = "Oscillo"
//! Echelle = 1.0
//! Actif = true
//! Canaux = 2
//! ```

use std::path::{Path, PathBuf};
use uidecraft_runtime::model::{Align, Value};
use uidecraft_runtime::registry::{ComponentDef, EventDef, PropDef, PropKind, Registry, common_props};

fn parse_color(s: &str) -> Option<[u8; 4]> {
    let h = s.trim().trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    match h.len() {
        6 => Some([byte(0)?, byte(2)?, byte(4)?, 255]),
        8 => Some([byte(0)?, byte(2)?, byte(4)?, byte(6)?]),
        _ => None,
    }
}

fn to_prop(name: &str, v: &toml::Value) -> Option<PropDef> {
    let (kind, default) = match v {
        toml::Value::Boolean(b) => (PropKind::Bool, Value::Bool(*b)),
        toml::Value::Integer(i) => (PropKind::Int, Value::Int(*i)),
        toml::Value::Float(f) => (PropKind::Float, Value::Float(*f)),
        toml::Value::String(s) => match parse_color(s).filter(|_| s.starts_with('#')) {
            Some(c) => (PropKind::Color, Value::Color(c)),
            None if s.contains('\n') => (PropKind::MultiText, Value::Text(s.clone())),
            None => (PropKind::Text, Value::Text(s.clone())),
        },
        toml::Value::Array(a) => {
            // liste de choix : la première valeur est la valeur par défaut
            let items: Vec<String> = a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect();
            let first = items.first().cloned().unwrap_or_default();
            (PropKind::Choice(items), Value::Text(first))
        }
        _ => return None,
    };
    Some(PropDef { name: name.to_owned(), kind, default, hint: String::new() })
}

/// Lit un fichier .toml et renvoie ses définitions.
pub fn parse(src: &str) -> Result<Vec<ComponentDef>, String> {
    let table: toml::Table = src.parse().map_err(|e: toml::de::Error| e.to_string())?;
    let list = table.get("composant").and_then(|v| v.as_array()).ok_or("aucune section [[composant]]")?;
    let mut out = Vec::new();
    for item in list {
        let Some(t) = item.as_table() else { continue };
        let Some(kind) = t.get("type").and_then(|v| v.as_str()) else {
            return Err("un [[composant]] n'a pas de « type »".into());
        };
        if !uidecraft_runtime::model::is_identifier(kind) {
            return Err(format!("type « {kind} » invalide (lettres, chiffres, _)"));
        }
        let num = |k: &str, d: f32| t.get(k).and_then(|v| v.as_float().or_else(|| v.as_integer().map(|i| i as f64))).map_or(d, |f| f as f32);
        let mut props: Vec<PropDef> =
            t.get("proprietes").and_then(|v| v.as_table()).map(|p| p.iter().filter_map(|(k, v)| to_prop(k, v)).collect()).unwrap_or_default();
        props.extend(common_props());
        let events = t
            .get("evenements")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|e| e.as_str()).map(|e| EventDef { name: e.to_owned(), arg: String::new() }).collect())
            .unwrap_or_default();
        out.push(ComponentDef {
            kind: kind.to_owned(),
            category: t.get("categorie").and_then(|v| v.as_str()).unwrap_or("Perso").to_owned(),
            description: t.get("description").and_then(|v| v.as_str()).unwrap_or("Composant perso").to_owned(),
            container: t.get("conteneur").and_then(|v| v.as_bool()).unwrap_or(false),
            default_size: (num("largeur", 160.0), num("hauteur", 80.0)),
            default_align: Align::None,
            props,
            events,
            color: t.get("couleur").and_then(|v| v.as_str()).and_then(parse_color),
            custom: true,
        });
    }
    Ok(out)
}

/// Dossiers où chercher les composants perso.
pub fn search_dirs(form_path: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(d) = exe.parent()
    {
        dirs.push(d.join("components"));
    }
    dirs.push(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/components")));
    if let Some(p) = form_path.and_then(Path::parent) {
        dirs.push(p.join("components"));
        if let Some(pp) = p.parent() {
            dirs.push(pp.join("components"));
        }
    }
    let mut seen = Vec::new();
    dirs.retain(|d| {
        let key = std::fs::canonicalize(d).unwrap_or_else(|_| d.clone());
        let new = !seen.contains(&key);
        seen.push(key);
        new && d.is_dir()
    });
    dirs
}

/// Charge les composants perso dans `reg`. Renvoie les messages pour le journal
/// et la liste (fichier, types déclarés).
pub fn load_into(reg: &mut Registry, form_path: Option<&Path>) -> (Vec<String>, Vec<(PathBuf, Vec<String>)>) {
    let mut log = Vec::new();
    let mut loaded = Vec::new();
    for dir in search_dirs(form_path) {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut files: Vec<PathBuf> = rd.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect();
        files.sort();
        for f in files {
            match std::fs::read_to_string(&f).map_err(|e| e.to_string()).and_then(|s| parse(&s)) {
                Ok(defs) => {
                    let names: Vec<String> = defs.iter().map(|d| d.kind.clone()).collect();
                    for d in defs {
                        reg.register(d);
                    }
                    log.push(format!("Plugin {} : {}", f.display(), names.join(", ")));
                    loaded.push((f.clone(), names));
                }
                Err(e) => log.push(format!("⚠ Plugin {} : {e}", f.display())),
            }
        }
    }
    (log, loaded)
}

#[cfg(test)]
mod tests {
    #[test]
    fn exemple() {
        let src = include_str!("../components/exemple.toml");
        let defs = super::parse(src).unwrap_or_else(|e| panic!("{e}"));
        assert!(defs.iter().any(|d| d.kind == "Oscilloscope"));
        let o = defs.iter().find(|d| d.kind == "Oscilloscope").unwrap_or_else(|| panic!());
        assert_eq!(o.color, Some([0x3B, 0x82, 0xF6, 255]));
        assert!(o.prop("Echelle").is_some());
    }
}
