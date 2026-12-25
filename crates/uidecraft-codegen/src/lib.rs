//! Génération d'un projet Cargo à partir d'une fiche, à la manière de Delphi :
//!
//! | fichier                   | rôle                               | régénéré ? |
//! |---------------------------|------------------------------------|------------|
//! | `forms/<fiche>.form`      | description de la fiche (le .dfm)  | toujours   |
//! | `src/<fiche>_gen.rs`      | aiguillage des événements, noms    | toujours   |
//! | `src/<fiche>.rs`          | **ton code** : les gestionnaires   | jamais écrasé, seuls les gestionnaires manquants sont ajoutés |
//! | `src/main.rs`             | démarrage                          | tant qu'il garde l'en-tête UIdeCraft |
//! | `Cargo.toml`              | `[package]` + runtime              | oui, tes dépendances entre repères conservées |
//! | `build.rs`                | icône et version de l'exe          | toujours |

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use uidecraft_runtime::model::{Form, snake_case};
use uidecraft_runtime::registry::Registry;

/// Repère avant lequel les nouveaux gestionnaires sont insérés dans le code utilisateur.
pub const HANDLER_MARKER: &str = "// <uidecraft:nouveaux-gestionnaires>";

/// Un gestionnaire attendu par la fiche.
#[derive(Clone, Debug, PartialEq)]
pub struct Handler {
    pub component: String,
    pub event: String,
    pub function: String,
    /// Description de l'argument `arg`.
    pub arg: String,
}

#[derive(Debug, Default)]
pub struct GenReport {
    pub written: Vec<PathBuf>,
    pub created: Vec<PathBuf>,
    /// Fichiers laissés tels quels car repris en main par l'utilisateur.
    pub kept: Vec<PathBuf>,
    pub new_handlers: Vec<String>,
}

/// Tous les gestionnaires liés dans la fiche (dans l'ordre de l'arbre, sans doublon de fonction).
pub fn handlers(form: &Form, registry: &Registry) -> Vec<Handler> {
    let mut out: Vec<Handler> = Vec::new();
    let mut push = |h: Handler| {
        if !h.function.is_empty() && !out.iter().any(|x| x.function == h.function && x.component == h.component && x.event == h.event) {
            out.push(h);
        }
    };
    for (ev, f) in &form.events {
        push(Handler { component: form.name.clone(), event: ev.clone(), function: f.clone(), arg: String::new() });
    }
    for c in form.all() {
        for (ev, f) in &c.events {
            let arg = registry.get(&c.kind).and_then(|d| d.events.iter().find(|e| &e.name == ev)).map(|e| e.arg.clone()).unwrap_or_default();
            push(Handler { component: c.name.clone(), event: ev.clone(), function: f.clone(), arg });
        }
    }
    out
}

/// Contenu de `src/<fiche>_gen.rs`.
pub fn gen_file(form: &Form, registry: &Registry) -> String {
    let module = snake_case(&form.name);
    let ty = &form.name;
    let mut s = String::new();
    let _ = writeln!(s, "// Fichier GÉNÉRÉ par UIdeCraft à partir de forms/{module}.form.");
    let _ = writeln!(s, "// Ne pas le modifier : il est réécrit à chaque génération. Ton code va dans {module}.rs.");
    let _ = writeln!(s);
    let _ = writeln!(s, "use super::{module}::{ty};");
    let _ = writeln!(s, "use uidecraft_runtime::prelude::*;");
    let _ = writeln!(s);
    let _ = writeln!(s, "/// Description de la fiche, intégrée à l'exécutable.");
    let _ = writeln!(s, "pub const FORM_SOURCE: &str = include_str!(\"../forms/{module}.form\");");
    let _ = writeln!(s);
    let _ = writeln!(s, "/// Noms des composants, à utiliser avec `host.text(names::EDIT1)` etc.");
    let _ = writeln!(s, "#[allow(dead_code)]");
    let _ = writeln!(s, "pub mod names {{");
    let _ = writeln!(s, "    pub const FORM: &str = {:?};", form.name);
    for c in form.all() {
        let _ = writeln!(s, "    pub const {}: &str = {:?}; // {}", snake_case(&c.name).to_uppercase(), c.name, c.kind);
    }
    let _ = writeln!(s, "}}");
    let _ = writeln!(s);
    let _ = writeln!(s, "impl FormLogic for {ty} {{");
    let hs = handlers(form, registry);
    let _ = writeln!(s, "    fn dispatch(&mut self, host: &mut FormHost, event: &Event) {{");
    if hs.is_empty() {
        let _ = writeln!(s, "        let _ = (host, event);");
    } else {
        let _ = writeln!(s, "        match (event.component.as_str(), event.event.as_str()) {{");
        for h in &hs {
            let _ = writeln!(s, "            ({:?}, {:?}) => self.{}(host, &event.arg),", h.component, h.event, h.function);
        }
        let _ = writeln!(s, "            _ => {{}}");
        let _ = writeln!(s, "        }}");
    }
    let _ = writeln!(s, "    }}");
    let _ = writeln!(s);
    let _ = writeln!(s, "    fn tick(&mut self, host: &mut FormHost, ctx: &uidecraft_runtime::egui::Context) {{");
    let _ = writeln!(s, "        {ty}::tick(self, host, ctx);");
    let _ = writeln!(s, "    }}");
    let _ = writeln!(s, "}}");
    s
}

fn handler_fn(h: &Handler) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "    /// {}.{}{}", h.component, h.event, if h.arg.is_empty() { String::new() } else { format!(" - arg : {}", h.arg) });
    let _ = writeln!(s, "    pub fn {}(&mut self, host: &mut FormHost, arg: &str) {{", h.function);
    let _ = writeln!(s, "        let _ = (host, arg);");
    let _ = writeln!(s, "    }}");
    s
}

/// Contenu initial de `src/<fiche>.rs`.
pub fn user_file(form: &Form, registry: &Registry) -> String {
    let ty = &form.name;
    let mut s = String::new();
    let _ = writeln!(s, "// Code de la fiche {ty}. Ce fichier t'appartient : UIdeCraft n'y ajoute");
    let _ = writeln!(s, "// que les gestionnaires manquants, juste avant le repère ci-dessous.");
    let _ = writeln!(s);
    let _ = writeln!(s, "#[allow(unused_imports)]");
    let _ = writeln!(s, "use super::{}_gen::names;", snake_case(ty));
    let _ = writeln!(s, "use uidecraft_runtime::prelude::*;");
    let _ = writeln!(s);
    let _ = writeln!(s, "#[derive(Default)]");
    let _ = writeln!(s, "pub struct {ty} {{");
    let _ = writeln!(s, "    // tes variables ici");
    let _ = writeln!(s, "}}");
    let _ = writeln!(s);
    let _ = writeln!(s, "impl {ty} {{");
    let _ = writeln!(s, "    /// Appelé à chaque image avant le rendu.");
    let _ = writeln!(s, "    pub fn tick(&mut self, host: &mut FormHost, ctx: &uidecraft_runtime::egui::Context) {{");
    let _ = writeln!(s, "        let _ = (host, ctx);");
    let _ = writeln!(s, "    }}");
    for h in handlers(form, registry) {
        let _ = writeln!(s);
        s.push_str(&handler_fn(&h));
    }
    let _ = writeln!(s);
    let _ = writeln!(s, "    {HANDLER_MARKER}");
    let _ = writeln!(s, "}}");
    s
}

/// Ajoute au code utilisateur existant les gestionnaires qui n'y figurent pas encore.
/// Renvoie le nouveau texte et la liste des fonctions ajoutées.
pub fn merge_user_file(existing: &str, form: &Form, registry: &Registry) -> (String, Vec<String>) {
    let missing: Vec<Handler> = handlers(form, registry).into_iter().filter(|h| !existing.contains(&format!("fn {}(", h.function))).collect();
    if missing.is_empty() {
        return (existing.to_owned(), Vec::new());
    }
    let mut block = String::new();
    for h in &missing {
        block.push_str(&handler_fn(h));
        block.push('\n');
    }
    let names = missing.iter().map(|h| h.function.clone()).collect();
    if let Some(pos) = existing.find(HANDLER_MARKER) {
        // insérer au début de la ligne du repère
        let line_start = existing[..pos].rfind('\n').map_or(0, |i| i + 1);
        let mut out = String::with_capacity(existing.len() + block.len());
        out.push_str(&existing[..line_start]);
        out.push_str(&block);
        out.push_str(&existing[line_start..]);
        (out, names)
    } else {
        let mut out = existing.trim_end().to_owned();
        let _ = write!(out, "\n\n// Ajouté par UIdeCraft\nimpl {} {{\n{block}    {HANDLER_MARKER}\n}}\n", form.name);
        (out, names)
    }
}

/// Informations du projet utilisées pour Cargo.toml, main.rs et les ressources de l'exe.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectInfo {
    /// Nom du paquet Cargo (et de l'exe).
    pub package: String,
    pub version: String,
    pub authors: Vec<String>,
    pub description: String,
    /// Nom du produit (ressources Windows).
    pub title: String,
    pub copyright: String,
    /// Chemin de l'icône .ico (relatif au dossier du projet ou absolu), vide = aucune.
    pub icon: String,
    /// Console visible en mode debug (sinon jamais de console).
    pub console_debug: bool,
    /// Spécification TOML de la dépendance, ex. `{ path = "H:/_src/uidecraft/crates/uidecraft-runtime" }`.
    pub runtime_dep: String,
}

impl ProjectInfo {
    /// Valeurs par défaut pour un projet créé dans `dir`.
    pub fn for_dir(dir: &Path, form: &Form) -> Self {
        Self {
            package: package_name(dir),
            version: "0.1.0".into(),
            authors: Vec::new(),
            description: String::new(),
            title: form.caption.clone(),
            copyright: String::new(),
            icon: String::new(),
            console_debug: true,
            runtime_dep: default_runtime_dep(),
        }
    }
}

/// Première ligne d'un main.rs géré par UIdeCraft : tant qu'elle est là, le fichier est réécrit.
pub const MAIN_HEADER: &str = "// Démarrage de l'application (géré par UIdeCraft";
const DEPS_BEGIN: &str = "# --- tes dépendances (conservées par UIdeCraft) ---";
const DEPS_END: &str = "# --- fin de tes dépendances ---";
const TAIL: &str = "# --- tes sections (conservées par UIdeCraft) ---";

pub fn main_file(form: &Form, info: &ProjectInfo) -> String {
    let m = snake_case(&form.name);
    let attr = if info.console_debug {
        "#![cfg_attr(not(debug_assertions), windows_subsystem = \"windows\")]"
    } else {
        "#![windows_subsystem = \"windows\"]"
    };
    format!(
        "{MAIN_HEADER} : supprime cette ligne pour reprendre la main sur ce fichier).\n\
         {attr}\n\n\
         mod {m};\nmod {m}_gen;\n\n\
         fn main() -> uidecraft_runtime::eframe::Result {{\n    \
         uidecraft_runtime::run({m}_gen::FORM_SOURCE, {m}::{ty}::default())\n}}\n",
        ty = form.name
    )
}

fn toml_str(s: &str) -> String {
    format!("{s:?}")
}

/// Cargo.toml : `[package]` et la dépendance au runtime sont réécrits, tes ajouts sont conservés.
pub fn cargo_toml(info: &ProjectInfo, existing: Option<&str>) -> String {
    let (mut deps, mut tail) = (String::new(), String::new());
    if let Some(old) = existing {
        if let (Some(a), Some(b)) = (old.find(DEPS_BEGIN), old.find(DEPS_END))
            && b > a
        {
            deps = old[a + DEPS_BEGIN.len()..b].trim_matches('\n').to_owned();
        }
        if let Some(t) = old.find(TAIL) {
            tail = old[t + TAIL.len()..].trim_matches('\n').to_owned();
        }
    }
    let authors: Vec<String> = info.authors.iter().filter(|a| !a.trim().is_empty()).map(|a| toml_str(a)).collect();
    let mut s = String::new();
    let _ = writeln!(s, "# Géré par UIdeCraft : [package] et uidecraft-runtime sont réécrits à chaque génération");
    let _ = writeln!(s, "# (Projet > Options du projet). Tes ajouts entre les repères sont conservés.");
    let _ = writeln!(s);
    let _ = writeln!(s, "[package]");
    let _ = writeln!(s, "name = {}", toml_str(&info.package));
    let _ = writeln!(s, "version = {}", toml_str(&info.version));
    let _ = writeln!(s, "edition = \"2024\"");
    if !authors.is_empty() {
        let _ = writeln!(s, "authors = [{}]", authors.join(", "));
    }
    if !info.description.is_empty() {
        let _ = writeln!(s, "description = {}", toml_str(&info.description));
    }
    let _ = writeln!(s);
    let _ = writeln!(s, "[dependencies]");
    let _ = writeln!(s, "uidecraft-runtime = {}", info.runtime_dep);
    let _ = writeln!(s, "{DEPS_BEGIN}");
    if !deps.is_empty() {
        let _ = writeln!(s, "{deps}");
    }
    let _ = writeln!(s, "{DEPS_END}");
    let _ = writeln!(s);
    let _ = writeln!(s, "[build-dependencies]");
    let _ = writeln!(s, "winresource = \"0.1\"");
    let _ = writeln!(s);
    let _ = writeln!(s, "[profile.dev.package.\"*\"]");
    let _ = writeln!(s, "opt-level = 2");
    let _ = writeln!(s);
    let _ = writeln!(s, "{TAIL}");
    if !tail.is_empty() {
        let _ = writeln!(s, "{tail}");
    }
    s
}

/// build.rs : icône et informations de version dans l'exe Windows.
pub fn build_rs(info: &ProjectInfo) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "// Fichier GÉNÉRÉ par UIdeCraft (Projet > Options du projet) : icône et version de l'exe Windows.");
    let _ = writeln!(s, "// Il est réécrit à chaque génération.");
    let _ = writeln!(s);
    let _ = writeln!(s, "fn main() {{");
    if !info.icon.is_empty() {
        let _ = writeln!(s, "    println!(\"cargo:rerun-if-changed={}\");", info.icon.replace('\\', "/"));
    }
    let _ = writeln!(s, "    if std::env::var(\"CARGO_CFG_TARGET_OS\").as_deref() != Ok(\"windows\") {{");
    let _ = writeln!(s, "        return;");
    let _ = writeln!(s, "    }}");
    let _ = writeln!(s, "    let mut res = winresource::WindowsResource::new();");
    if !info.icon.is_empty() {
        let _ = writeln!(s, "    res.set_icon({:?});", info.icon.replace('\\', "/"));
    }
    for (k, v) in [
        ("ProductName", &info.title),
        ("FileDescription", if info.description.is_empty() { &info.title } else { &info.description }),
        ("LegalCopyright", &info.copyright),
        ("CompanyName", &info.authors.join(", ")),
    ] {
        if !v.is_empty() {
            let _ = writeln!(s, "    res.set({k:?}, {v:?});");
        }
    }
    let _ = writeln!(s, "    if let Err(e) = res.compile() {{");
    let _ = writeln!(s, "        println!(\"cargo:warning=ressources Windows non intégrées : {{e}}\");");
    let _ = writeln!(s, "    }}");
    let _ = writeln!(s, "}}");
    s
}

/// Nom de paquet Cargo valide à partir d'un nom de dossier.
pub fn package_name(dir: &Path) -> String {
    let raw = dir.file_name().and_then(|s| s.to_str()).unwrap_or("mon_appli");
    let mut s: String = raw.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    if s.is_empty() || s.starts_with(|c: char| c.is_ascii_digit()) {
        s.insert_str(0, "appli_");
    }
    s
}

/// Dépôt utilisé quand aucun dossier local du runtime n'est trouvé.
const RUNTIME_GIT: &str = "https://github.com/FeBeSoft/uidecraft";

/// Dépendance par défaut vers le runtime : le dossier `runtime` livré à côté de l'exe,
/// sinon le dossier de ce dépôt (poste de développement), sinon le dépôt GitHub.
pub fn default_runtime_dep() -> String {
    let shipped = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("runtime")));
    let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("uidecraft-runtime");
    runtime_dep_from(shipped.into_iter().chain([dev]))
}

fn runtime_dep_from(dirs: impl IntoIterator<Item = PathBuf>) -> String {
    for p in dirs {
        if p.join("Cargo.toml").is_file() {
            let p = fs::canonicalize(&p).unwrap_or(p);
            let s = p.to_string_lossy().replace('\\', "/");
            return format!("{{ path = \"{}\" }}", s.strip_prefix("//?/").unwrap_or(&s));
        }
    }
    format!("{{ git = \"{RUNTIME_GIT}\" }}")
}

/// Génère (ou met à jour) le projet Cargo de la fiche dans `dir`.
pub fn generate_project(form: &Form, dir: &Path, info: &ProjectInfo, registry: &Registry) -> io::Result<GenReport> {
    let mut rep = GenReport::default();
    let m = snake_case(&form.name);
    fs::create_dir_all(dir.join("src"))?;
    fs::create_dir_all(dir.join("forms"))?;

    let ron = form.to_ron().map_err(io::Error::other)?;
    let fp = dir.join("forms").join(format!("{m}.form"));
    fs::write(&fp, ron)?;
    rep.written.push(fp);

    let gp = dir.join("src").join(format!("{m}_gen.rs"));
    fs::write(&gp, gen_file(form, registry))?;
    rep.written.push(gp);

    let up = dir.join("src").join(format!("{m}.rs"));
    if up.exists() {
        let existing = fs::read_to_string(&up)?;
        let (merged, added) = merge_user_file(&existing, form, registry);
        if !added.is_empty() {
            fs::write(&up, merged)?;
            rep.written.push(up);
            rep.new_handlers = added;
        }
    } else {
        fs::write(&up, user_file(form, registry))?;
        rep.new_handlers = handlers(form, registry).into_iter().map(|h| h.function).collect();
        rep.created.push(up);
    }

    // main.rs : réécrit tant qu'il porte l'en-tête UIdeCraft
    let mp = dir.join("src").join("main.rs");
    let managed = fs::read_to_string(&mp).map(|s| s.starts_with(MAIN_HEADER)).unwrap_or(true);
    if managed {
        let new = !mp.exists();
        fs::write(&mp, main_file(form, info))?;
        if new { rep.created.push(mp) } else { rep.written.push(mp) }
    } else {
        rep.kept.push(mp);
    }

    // Cargo.toml : sauvegarde de l'ancien s'il n'a pas les repères UIdeCraft
    let cp = dir.join("Cargo.toml");
    let old = fs::read_to_string(&cp).ok();
    if let Some(o) = &old
        && !o.contains(DEPS_BEGIN)
    {
        fs::write(dir.join("Cargo.toml.bak"), o)?;
        rep.created.push(dir.join("Cargo.toml.bak"));
    }
    fs::write(&cp, cargo_toml(info, old.as_deref().filter(|o| o.contains(DEPS_BEGIN))))?;
    if old.is_some() {
        rep.written.push(cp)
    } else {
        rep.created.push(cp)
    }

    let bp = dir.join("build.rs");
    fs::write(&bp, build_rs(info))?;
    rep.written.push(bp);

    let gi = dir.join(".gitignore");
    if !gi.exists() {
        fs::write(&gi, "/target\n")?;
        rep.created.push(gi);
    }
    Ok(rep)
}

#[cfg(test)]
mod tests {
    use super::*;
    use uidecraft_runtime::model::Value;

    fn demo() -> (Form, Registry) {
        let reg = Registry::builtin();
        let mut f = Form::default();
        let mut b = reg.get("Button").map(|d| d.instantiate("Button1".into(), 8.0, 8.0)).unwrap_or_else(|| panic!("Button"));
        b.events.insert("OnClick".into(), "button1_click".into());
        b.set("Caption", Value::Text("OK".into()));
        f.children.push(b);
        (f, reg)
    }

    #[test]
    fn user_code_is_preserved() {
        let (mut f, reg) = demo();
        let user = user_file(&f, &reg).replace("let _ = (host, arg);", "host.set_text(\"Button1\", \"cliqué !\");");
        assert!(user.contains("fn button1_click("));
        // nouvel événement lié
        let mut e = reg.get("Edit").map(|d| d.instantiate("Edit1".into(), 8.0, 40.0)).unwrap_or_else(|| panic!("Edit"));
        e.events.insert("OnChange".into(), "edit1_change".into());
        f.children.push(e);
        let (merged, added) = merge_user_file(&user, &f, &reg);
        assert_eq!(added, vec!["edit1_change".to_string()]);
        assert!(merged.contains("cliqué !"));
        assert!(merged.contains("fn edit1_change("));
        assert!(merged.find("fn edit1_change(") < merged.find(HANDLER_MARKER));
        // idempotent
        let (again, none) = merge_user_file(&merged, &f, &reg);
        assert!(none.is_empty());
        assert_eq!(again, merged);
    }

    #[test]
    fn cargo_toml_keeps_user_deps() {
        let (f, _) = demo();
        let mut info = ProjectInfo::for_dir(Path::new("/tmp/mon projet"), &f);
        assert_eq!(info.package, "mon_projet");
        let first = cargo_toml(&info, None);
        let edited = first.replace(DEPS_END, &format!("serialport = \"4\"\n{DEPS_END}")).replace(TAIL, &format!("{TAIL}\n[features]\nmaison = []"));
        info.version = "1.2.3".into();
        let again = cargo_toml(&info, Some(&edited));
        assert!(again.contains("version = \"1.2.3\""));
        assert!(again.contains("serialport = \"4\""));
        assert!(again.contains("[features]\nmaison = []"));
        assert_eq!(cargo_toml(&info, Some(&again)), again);
        assert!(again.parse::<String>().is_ok());
    }

    #[test]
    fn runtime_dep_falls_back_to_git() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
        let missing = here.join("absent");
        assert!(runtime_dep_from([missing.clone(), here]).starts_with("{ path = "));
        assert_eq!(runtime_dep_from([missing]), format!("{{ git = \"{RUNTIME_GIT}\" }}"));
    }

    #[test]
    fn gen_contains_dispatch() {
        let (f, reg) = demo();
        let g = gen_file(&f, &reg);
        assert!(g.contains("(\"Button1\", \"OnClick\") => self.button1_click(host, &event.arg)"));
        assert!(g.contains("pub const BUTTON1: &str = \"Button1\";"));
    }
}
