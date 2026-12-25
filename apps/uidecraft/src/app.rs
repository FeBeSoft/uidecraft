//! État de l'IDE : fiche, projet, réglages, historique, menus et disposition générale.

use crate::config::{self, Settings};
use crate::project::{self, Project};
use crate::theme;
use crate::workspace::DockUi;
use eframe::egui::{self, Key, KeyboardShortcut, Modifiers, RichText};
use std::path::{Path, PathBuf};
use uidecraft_runtime::host::FormHost;
use uidecraft_runtime::model::{Component, Form, Path as CPath, snake_case};
use uidecraft_runtime::registry::Registry;
use uidecraft_runtime::render::Placed;

#[derive(Clone, Debug, PartialEq)]
pub enum Sel {
    Form,
    Comp(CPath),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InspectorTab {
    Props,
    Events,
}

/// Action en attente d'une confirmation « enregistrer les modifications ? ».
#[derive(Clone, Debug)]
pub enum Pending {
    New,
    NewProject,
    Open(Option<PathBuf>),
    Quit,
}

pub struct IdeApp {
    pub form: Form,
    pub path: Option<PathBuf>,
    pub saved: Form,
    pub registry: Registry,
    pub sel: Sel,
    /// Composant choisi dans la palette, à déposer au prochain clic.
    pub tool: Option<String>,
    pub drag: crate::designer::Drag,
    pub undo: Vec<Form>,
    pub redo: Vec<Form>,
    pub snapshot: Form,
    pub clipboard: Option<Component>,
    pub preview: Option<FormHost>,
    pub preview_src: Option<Form>,
    pub log: Vec<String>,
    // projet
    pub project: Option<Project>,
    pub project_path: Option<PathBuf>,
    pub project_dir: Option<PathBuf>,
    pub saved_project: Option<Project>,
    // réglages et espace de travail
    pub settings: Settings,
    pub saved_settings: Settings,
    pub last_save: f64,
    pub applied_dark: Option<bool>,
    pub import_settings: Option<Settings>,
    pub dock: DockUi,
    pub ws_names: Vec<String>,
    pub ws_new_name: String,
    pub ws_save_prompt: bool,
    pub plugin_files: Vec<(PathBuf, Vec<String>)>,
    // fenêtres
    pub options_open: bool,
    pub opt_page: &'static str,
    pub opt_tab: usize,
    pub about_images: Option<crate::about::Textures>,
    pub project_open: bool,
    pub prj_page: &'static str,
    pub prj_tab: usize,
    // concepteur / inspecteur
    pub inspector_tab: InspectorTab,
    pub placed: Vec<Placed>,
    pub pointer_form: Option<egui::Pos2>,
    pub pending: Option<Pending>,
    pub name_buf: Option<(String, String)>,
    pub allow_close: bool,
    pub insp_w: f32,
}

impl IdeApp {
    pub fn new(cc: &eframe::CreationContext<'_>, open: Option<PathBuf>, settings: Settings) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Self::with_settings(open, settings)
    }

    /// État de départ, sans dépendre de la fenêtre (utilisé aussi par les tests).
    pub fn with_settings(open: Option<PathBuf>, settings: Settings) -> Self {
        let form = crate::demo::demo_form();
        let mut app = Self {
            saved: form.clone(),
            snapshot: form.clone(),
            form,
            path: None,
            registry: Registry::builtin(),
            sel: Sel::Form,
            tool: None,
            drag: crate::designer::Drag::None,
            undo: Vec::new(),
            redo: Vec::new(),
            clipboard: None,
            preview: None,
            preview_src: None,
            log: vec![format!("UIdeCraft {} - prêt. Réglages : {}", crate::about::version(), config::config_dir().display())],
            project: None,
            project_path: None,
            project_dir: None,
            saved_project: None,
            saved_settings: settings.clone(),
            settings,
            last_save: 0.0,
            applied_dark: None,
            import_settings: None,
            dock: DockUi::default(),
            ws_names: config::workspace_names(),
            ws_new_name: String::new(),
            ws_save_prompt: false,
            plugin_files: Vec::new(),
            options_open: false,
            opt_page: "general",
            opt_tab: 0,
            about_images: None,
            project_open: false,
            prj_page: "application",
            prj_tab: 0,
            inspector_tab: InspectorTab::Props,
            placed: Vec::new(),
            pointer_form: None,
            pending: None,
            name_buf: None,
            allow_close: false,
            insp_w: 180.0,
        };
        if !app.settings.restore_workspace {
            app.settings.layout = crate::workspace::Layout::default();
        }
        app.ws_new_name = app.settings.workspace.clone();
        let start = open.or_else(|| app.settings.reopen_last.then(|| app.settings.recent.first().cloned()).flatten().filter(|p| p.exists()));
        match start {
            Some(p) => app.open_path(&p),
            None => app.reload_plugins(),
        }
        app
    }

    pub fn msg(&mut self, s: impl Into<String>) {
        self.log.push(s.into());
        let max = self.settings.log_max.max(100);
        if self.log.len() > max {
            let cut = self.log.len() - max;
            self.log.drain(0..cut);
        }
    }

    pub fn dirty(&self) -> bool {
        self.form != self.saved || self.project != self.saved_project
    }

    pub fn reload_plugins(&mut self) {
        let mut reg = Registry::builtin();
        let (msgs, files) = crate::plugins::load_into(&mut reg, self.path.as_deref());
        self.registry = reg;
        self.plugin_files = files;
        for m in msgs {
            self.msg(m);
        }
    }

    // ------------------------------------------------------------------ fichiers

    fn reset_history(&mut self) {
        self.saved = self.form.clone();
        self.snapshot = self.form.clone();
        self.undo.clear();
        self.redo.clear();
        self.sel = Sel::Form;
    }

    pub fn new_form(&mut self) {
        self.form = Form::default();
        self.path = None;
        self.close_project();
        self.reset_history();
        self.msg("Nouvelle fiche.");
    }

    fn close_project(&mut self) {
        self.project = None;
        self.project_path = None;
        self.project_dir = None;
        self.saved_project = None;
    }

    pub fn open_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Projet ou fiche UIdeCraft", &[project::EXT, "form"])
            .add_filter("Projet UIdeCraft", &[project::EXT])
            .add_filter("Fiche UIdeCraft", &["form"])
            .set_title("Ouvrir un projet ou une fiche")
            .pick_file()
        {
            self.open_path(&p);
        }
    }

    /// Ouvre un projet (.uideproj) ou une fiche (.form, avec son projet s'il existe).
    pub fn open_path(&mut self, p: &Path) {
        let is_project = p.extension().is_some_and(|e| e == project::EXT);
        let (proj_path, form_path) = if is_project {
            match Project::load(p) {
                Ok(pr) => {
                    let dir = p.parent().map(Path::to_path_buf).unwrap_or_default();
                    let fp = dir.join(&pr.main_form);
                    (Some((p.to_path_buf(), pr)), fp)
                }
                Err(e) => {
                    self.msg(format!("⚠ Projet illisible {} : {e}", p.display()));
                    return;
                }
            }
        } else {
            let pp = project::find_for_form(p).and_then(|pp| Project::load(&pp).ok().map(|pr| (pp, pr)));
            (pp, p.to_path_buf())
        };
        let form = std::fs::read_to_string(&form_path).map_err(|e| e.to_string()).and_then(|s| Form::from_ron(&s).map_err(|e| e.to_string()));
        match form {
            Ok(f) => {
                self.form = f;
                self.path = Some(form_path.clone());
                self.reset_history();
                match proj_path {
                    Some((pp, pr)) => {
                        self.project_dir = pp.parent().map(Path::to_path_buf);
                        self.saved_project = Some(pr.clone());
                        self.project = Some(pr);
                        self.msg(format!("Projet ouvert : {}", pp.display()));
                        self.settings.push_recent(&pp);
                        self.project_path = Some(pp);
                    }
                    None => {
                        self.close_project();
                        self.msg(format!("Fiche ouverte : {}", form_path.display()));
                        self.settings.push_recent(&form_path);
                    }
                }
                self.reload_plugins();
            }
            Err(e) => self.msg(format!("⚠ Impossible d'ouvrir {} : {e}", form_path.display())),
        }
    }

    /// Renvoie vrai si tout a été enregistré.
    pub fn save(&mut self) -> bool {
        let ok = match self.path.clone() {
            Some(p) => self.save_to(&p),
            None => self.save_as(),
        };
        ok && (self.project.is_none() || self.save_project())
    }

    pub fn save_as(&mut self) -> bool {
        let name = format!("{}.form", snake_case(&self.form.name));
        let mut dlg = rfd::FileDialog::new().add_filter("Fiche UIdeCraft", &["form"]).set_file_name(name).set_title("Enregistrer la fiche");
        if let Some(d) = &self.project_dir {
            dlg = dlg.set_directory(d.join("forms"));
        }
        let Some(p) = dlg.save_file() else { return false };
        let p = if p.extension().is_none() { p.with_extension("form") } else { p };
        let ok = self.save_to(&p);
        if ok {
            self.path = Some(p.clone());
            if self.project.is_none() {
                self.settings.push_recent(&p);
            }
        }
        ok
    }

    fn save_to(&mut self, p: &Path) -> bool {
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let res = self.form.to_ron().map_err(|e| e.to_string()).and_then(|s| std::fs::write(p, s).map_err(|e| e.to_string()));
        match res {
            Ok(()) => {
                self.saved = self.form.clone();
                self.msg(format!("Fiche enregistrée : {}", p.display()));
                true
            }
            Err(e) => {
                self.msg(format!("⚠ Échec de l'enregistrement : {e}"));
                false
            }
        }
    }

    pub fn save_project(&mut self) -> bool {
        let (Some(pr), Some(pp)) = (self.project.clone(), self.project_path.clone()) else { return false };
        match pr.save(&pp) {
            Ok(()) => {
                self.saved_project = Some(pr);
                self.msg(format!("Projet enregistré : {}", pp.display()));
                true
            }
            Err(e) => {
                self.msg(format!("⚠ Projet non enregistré : {e}"));
                false
            }
        }
    }

    /// Lance l'action, en demandant d'abord s'il faut enregistrer.
    pub fn request(&mut self, action: Pending) {
        if self.dirty() {
            self.pending = Some(action);
        } else {
            self.run_pending(action);
        }
    }

    pub fn run_pending(&mut self, action: Pending) {
        match action {
            Pending::New => self.new_form(),
            Pending::NewProject => {
                self.new_form();
                self.create_project_dialog();
            }
            Pending::Open(Some(p)) => self.open_path(&p),
            Pending::Open(None) => self.open_dialog(),
            Pending::Quit => self.allow_close = true,
        }
    }

    // ------------------------------------------------------------------ projet

    /// Crée le projet de la fiche courante dans un dossier choisi. Renvoie vrai si créé.
    pub fn create_project_dialog(&mut self) -> bool {
        let mut dlg = rfd::FileDialog::new().set_title("Dossier du nouveau projet (un dossier vide ou à créer)");
        if let Some(d) = self.path.as_ref().and_then(|p| p.parent()) {
            dlg = dlg.set_directory(d);
        }
        let Some(dir) = dlg.pick_folder() else { return false };
        let pr = Project::new(&dir, &self.form, &self.settings.default_author);
        let pp = pr.file_in(&dir);
        self.path = Some(dir.join(&pr.main_form));
        self.project = Some(pr);
        self.project_path = Some(pp.clone());
        self.project_dir = Some(dir);
        let ok = self.save();
        if ok {
            self.settings.push_recent(&pp);
            self.msg("Projet créé. Ses options : Projet > Options du projet (Ctrl+Maj+F11).");
        }
        ok
    }

    pub fn generate(&mut self) {
        if self.project.is_none() && !self.create_project_dialog() {
            return;
        }
        let (Some(pr), Some(dir)) = (self.project.clone(), self.project_dir.clone()) else { return };
        if !project::valid_version(&pr.version) {
            self.msg(format!("⚠ Version « {} » invalide (forme x.y.z) : Projet > Options du projet > Version.", pr.version));
            return;
        }
        let info = pr.info(&self.settings.effective_runtime_dep());
        match uidecraft_codegen::generate_project(&self.form, &dir, &info, &self.registry) {
            Ok(rep) => {
                self.msg(format!("Projet généré dans {}", dir.display()));
                for p in &rep.created {
                    self.msg(format!("  créé : {}", p.display()));
                }
                for p in &rep.written {
                    self.msg(format!("  écrit : {}", p.display()));
                }
                for p in &rep.kept {
                    self.msg(format!("  conservé (repris en main) : {}", p.display()));
                }
                if !rep.new_handlers.is_empty() {
                    self.msg(format!("  gestionnaires ajoutés : {}", rep.new_handlers.join(", ")));
                }
                let fp = dir.join("forms").join(format!("{}.form", snake_case(&self.form.name)));
                let rel = format!("forms/{}.form", snake_case(&self.form.name));
                if let Some(p) = self.project.as_mut() {
                    if !p.forms.contains(&rel) {
                        p.forms.push(rel.clone());
                    }
                    if !p.forms.contains(&p.main_form) {
                        p.main_form = rel;
                    }
                }
                self.path = Some(fp);
                self.saved = self.form.clone();
                self.save_project();
                if self.settings.open_folder_after_gen {
                    self.open_folder(&dir);
                }
            }
            Err(e) => self.msg(format!("⚠ Génération impossible : {e}")),
        }
    }

    pub fn cargo_run(&mut self) {
        self.generate();
        let (Some(dir), Some(pr)) = (self.project_dir.clone(), self.project.clone()) else { return };
        let cmd = if pr.release { "cargo run --release" } else { "cargo run" };
        #[cfg(windows)]
        let res = std::process::Command::new("cmd").args(["/C", "start", "UIdeCraft - cargo run", "cmd", "/K", cmd]).current_dir(&dir).spawn();
        #[cfg(not(windows))]
        let res = std::process::Command::new("sh").args(["-c", cmd]).current_dir(&dir).spawn();
        match res {
            Ok(_) => self.msg(format!("{cmd} lancé dans {}", dir.display())),
            Err(e) => self.msg(format!("⚠ {cmd} : {e}")),
        }
    }

    pub fn open_folder(&mut self, dir: &Path) {
        #[cfg(windows)]
        let res = std::process::Command::new("explorer").arg(dir).spawn();
        #[cfg(not(windows))]
        let res = std::process::Command::new("xdg-open").arg(dir).spawn();
        if let Err(e) = res {
            self.msg(format!("⚠ {e}"));
        }
    }

    // ------------------------------------------------------------------ espaces de travail

    pub fn load_workspace(&mut self, ctx: &egui::Context, name: &str) {
        match config::load_workspace(name) {
            Some(l) => {
                self.apply_layout(ctx, l);
                self.settings.workspace = name.to_owned();
                self.ws_new_name = name.to_owned();
                self.msg(format!("Espace de travail « {name} » chargé."));
            }
            None => self.msg(format!("⚠ Espace « {name} » introuvable.")),
        }
    }

    pub fn save_workspace(&mut self, name: &str) {
        if name.is_empty() {
            self.msg("⚠ Donne un nom à l'espace de travail.");
            return;
        }
        match config::save_workspace(name, &self.settings.layout) {
            Ok(()) => {
                self.settings.workspace = name.to_owned();
                self.ws_names = config::workspace_names();
                self.msg(format!("Espace de travail « {name} » enregistré."));
            }
            Err(e) => self.msg(format!("⚠ Espace non enregistré : {e}")),
        }
    }

    pub fn delete_workspace(&mut self, name: &str) {
        match config::delete_workspace(name) {
            Ok(()) => {
                self.ws_names = config::workspace_names();
                if self.settings.workspace == name {
                    self.settings.workspace = "Défaut".into();
                }
                self.msg(format!("Espace « {name} » supprimé."));
            }
            Err(e) => self.msg(format!("⚠ {e}")),
        }
    }

    /// Enregistre les réglages (et la disposition courante) quand ils ont changé.
    fn autosave(&mut self, ctx: &egui::Context, force: bool) {
        let (now, busy) = ctx.input(|i| (i.time, i.pointer.any_down()));
        if self.settings != self.saved_settings && (force || (!busy && now - self.last_save > 2.0)) {
            match self.settings.save() {
                Ok(()) => self.saved_settings = self.settings.clone(),
                Err(e) => self.msg(format!("⚠ Réglages non enregistrés : {e}")),
            }
            self.last_save = now;
        }
    }

    pub fn open_options(&mut self, page: &'static str, tab: usize) {
        self.options_open = true;
        self.opt_page = page;
        self.opt_tab = tab;
    }

    // ------------------------------------------------------------------ historique

    pub fn track_history(&mut self, ctx: &egui::Context) {
        let busy = ctx.input(|i| i.pointer.any_down()) || ctx.egui_wants_keyboard_input();
        if !busy && self.form != self.snapshot {
            let prev = std::mem::replace(&mut self.snapshot, self.form.clone());
            self.undo.push(prev);
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }

    pub fn do_undo(&mut self) {
        if let Some(prev) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.form, prev));
            self.snapshot = self.form.clone();
            self.fix_selection();
        }
    }

    pub fn do_redo(&mut self) {
        if let Some(next) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.form, next));
            self.snapshot = self.form.clone();
            self.fix_selection();
        }
    }

    pub fn fix_selection(&mut self) {
        if let Sel::Comp(p) = &self.sel
            && self.form.get(p).is_none()
        {
            self.sel = Sel::Form;
        }
    }

    // ------------------------------------------------------------------ édition

    pub fn selected(&self) -> Option<&Component> {
        match &self.sel {
            Sel::Comp(p) => self.form.get(p),
            Sel::Form => None,
        }
    }

    pub fn is_container_kind(&self, kind: &str) -> bool {
        self.registry.get(kind).is_some_and(|d| d.container)
    }

    /// Conteneur où coller / ajouter : la sélection si c'est un conteneur, sinon son parent.
    pub fn target_container(&self) -> CPath {
        match &self.sel {
            Sel::Form => Vec::new(),
            Sel::Comp(p) => match self.form.get(p) {
                Some(c) if self.is_container_kind(&c.kind) => p.clone(),
                _ => p[..p.len().saturating_sub(1)].to_vec(),
            },
        }
    }

    /// Ajoute un composant dans le conteneur `parent`, en position (x, y) relative à sa zone cliente.
    pub fn add_component(&mut self, kind: &str, parent: CPath, x: f32, y: f32) {
        let Some(def) = self.registry.get(kind).cloned() else { return };
        let mut parent = parent;
        // un TabSheet va dans un PageControl
        if kind == "TabSheet" {
            if let Some(pc) = self.form.get(&parent).filter(|c| c.kind == "TabSheet").map(|_| parent[..parent.len() - 1].to_vec()) {
                parent = pc;
            }
            if self.form.get(&parent).is_none_or(|c| c.kind != "PageControl") {
                self.msg("Un TabSheet se dépose dans un PageControl.");
                return;
            }
        }
        let name = self.form.unique_name(kind);
        let mut comp = def.instantiate(name.clone(), x, y);
        if kind == "PageControl" {
            for i in 1..=2 {
                let tname = format!("{}_Page{i}", name);
                if let Some(td) = self.registry.get("TabSheet") {
                    let mut t = td.instantiate(tname, 0.0, 0.0);
                    t.set("Caption", uidecraft_runtime::model::Value::Text(format!("Onglet {i}")));
                    comp.children.push(t);
                }
            }
        }
        let Some(list) = self.form.children_mut(&parent) else { return };
        list.push(comp);
        let idx = list.len() - 1;
        let mut p = parent;
        p.push(idx);
        if kind == "TabSheet" {
            let n = idx as i64;
            if let Some(pc) = self.form.get_mut(&p[..p.len() - 1]) {
                pc.set("ActivePage", uidecraft_runtime::model::Value::Int(n));
            }
        }
        self.sel = Sel::Comp(p);
        self.msg(format!("Ajouté : {name} ({kind})"));
    }

    pub fn delete_selected(&mut self) {
        if let Sel::Comp(p) = self.sel.clone()
            && let Some(c) = self.form.remove(&p)
        {
            self.msg(format!("Supprimé : {}", c.name));
            self.sel = if p.len() > 1 { Sel::Comp(p[..p.len() - 1].to_vec()) } else { Sel::Form };
        }
    }

    pub fn copy_selected(&mut self) -> bool {
        match self.selected().cloned() {
            Some(c) => {
                self.msg(format!("Copié : {}", c.name));
                self.clipboard = Some(c);
                true
            }
            None => false,
        }
    }

    pub fn cut_selected(&mut self) {
        if self.copy_selected() {
            self.delete_selected();
        }
    }

    /// Renomme récursivement une copie pour éviter les doublons, et oublie ses gestionnaires
    /// (comme Delphi lors d'un collage dans une autre fiche).
    fn uniquify(&self, c: &mut Component, taken: &mut Vec<String>) {
        let exists = self.form.all().iter().any(|x| x.name == c.name) || taken.contains(&c.name);
        if exists {
            let base: String = c.name.trim_end_matches(|ch: char| ch.is_ascii_digit()).to_owned();
            let base = if base.is_empty() { c.kind.clone() } else { base };
            let mut n = 1;
            loop {
                let cand = format!("{base}{n}");
                if !self.form.all().iter().any(|x| x.name == cand) && !taken.contains(&cand) {
                    c.name = cand;
                    break;
                }
                n += 1;
            }
            c.events.clear();
        }
        taken.push(c.name.clone());
        for ch in &mut c.children {
            self.uniquify(ch, taken);
        }
    }

    pub fn paste(&mut self) {
        let Some(mut c) = self.clipboard.clone() else { return };
        let mut taken = Vec::new();
        self.uniquify(&mut c, &mut taken);
        if c.align == uidecraft_runtime::model::Align::None {
            c.left += self.settings.grid;
            c.top += self.settings.grid;
        }
        let parent = self.target_container();
        let name = c.name.clone();
        if let Some(list) = self.form.children_mut(&parent) {
            list.push(c);
            let mut p = parent;
            p.push(list.len() - 1);
            self.sel = Sel::Comp(p);
            self.msg(format!("Collé : {name}"));
        }
    }

    pub fn duplicate(&mut self) {
        let keep = self.clipboard.clone();
        if self.copy_selected()
            && let Sel::Comp(p) = self.sel.clone()
        {
            if p.len() > 1 {
                self.sel = Sel::Comp(p[..p.len() - 1].to_vec());
            } else {
                self.sel = Sel::Form;
            }
            // coller dans le même parent
            let parent = p[..p.len() - 1].to_vec();
            let Some(mut c) = self.clipboard.clone() else { return };
            let mut taken = Vec::new();
            self.uniquify(&mut c, &mut taken);
            c.left += self.settings.grid;
            c.top += self.settings.grid;
            if let Some(list) = self.form.children_mut(&parent) {
                list.push(c);
                let mut np = parent;
                np.push(list.len() - 1);
                self.sel = Sel::Comp(np);
            }
        }
        self.clipboard = keep;
    }

    /// Déplace le composant au début (arrière-plan) ou à la fin (premier plan) de son parent.
    pub fn reorder(&mut self, to_front: bool) {
        let Sel::Comp(p) = self.sel.clone() else { return };
        let Some((&last, parent)) = p.split_last() else { return };
        let Some(list) = self.form.children_mut(parent) else { return };
        if last >= list.len() {
            return;
        }
        let c = list.remove(last);
        let idx = if to_front {
            list.push(c);
            list.len() - 1
        } else {
            list.insert(0, c);
            0
        };
        let mut np = parent.to_vec();
        np.push(idx);
        self.sel = Sel::Comp(np);
    }

    pub fn select_parent(&mut self) {
        if let Sel::Comp(p) = &self.sel {
            self.sel = if p.len() > 1 { Sel::Comp(p[..p.len() - 1].to_vec()) } else { Sel::Form };
        }
    }

    /// Sélectionne un chemin et rend visibles les onglets qui le contiennent.
    pub fn select(&mut self, p: CPath) {
        for depth in 1..p.len() {
            let parent = &p[..depth];
            let idx = p[depth] as i64;
            if let Some(c) = self.form.get_mut(parent)
                && c.kind == "PageControl"
                && c.i64("ActivePage", 0) != idx
            {
                c.set("ActivePage", uidecraft_runtime::model::Value::Int(idx));
            }
        }
        self.sel = Sel::Comp(p);
    }

    // ------------------------------------------------------------------ clavier

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let sc = |m: Modifiers, k: Key| KeyboardShortcut::new(m, k);
        let consume = |s: KeyboardShortcut| ctx.input_mut(|i| i.consume_shortcut(&s));
        if consume(sc(Modifiers::COMMAND, Key::S)) {
            self.save();
        }
        if consume(sc(Modifiers::COMMAND, Key::O)) {
            self.request(Pending::Open(None));
        }
        if consume(sc(Modifiers::COMMAND, Key::N)) {
            self.request(Pending::New);
        }
        if consume(sc(Modifiers::COMMAND, Key::G)) {
            self.generate();
        }
        if consume(sc(Modifiers::NONE, Key::F9)) {
            self.toggle_preview();
        }
        if consume(sc(Modifiers::COMMAND | Modifiers::SHIFT, Key::F11)) {
            self.project_open = !self.project_open;
        }
        if consume(sc(Modifiers::COMMAND, Key::Comma)) {
            self.open_options("general", 0);
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        if consume(sc(Modifiers::COMMAND, Key::Z)) {
            self.do_undo();
        }
        if consume(sc(Modifiers::COMMAND, Key::Y)) || consume(sc(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)) {
            self.do_redo();
        }
        if consume(sc(Modifiers::COMMAND, Key::D)) {
            self.duplicate();
        }
        // copier / couper / coller arrivent comme événements dédiés sur la plupart des plateformes
        let (copy, cut, paste) = ctx.input(|i| {
            let mut r = (false, false, false);
            for e in &i.events {
                match e {
                    egui::Event::Copy => r.0 = true,
                    egui::Event::Cut => r.1 = true,
                    egui::Event::Paste(_) => r.2 = true,
                    _ => {}
                }
            }
            r
        });
        if copy || consume(sc(Modifiers::COMMAND, Key::C)) {
            self.copy_selected();
        }
        if cut || consume(sc(Modifiers::COMMAND, Key::X)) {
            self.cut_selected();
        }
        if paste || consume(sc(Modifiers::COMMAND, Key::V)) {
            self.paste();
        }
        if consume(sc(Modifiers::NONE, Key::Delete)) {
            self.delete_selected();
        }
        if consume(sc(Modifiers::NONE, Key::Escape)) {
            if self.tool.is_some() {
                self.tool = None;
            } else {
                self.select_parent();
            }
        }
        // flèches : déplacer d'un pixel ; Maj + flèches : redimensionner ; Ctrl : d'un pas de grille
        let step = if ctx.input(|i| i.modifiers.command) { self.settings.grid } else { 1.0 };
        let resize = ctx.input(|i| i.modifiers.shift);
        let mut d = egui::Vec2::ZERO;
        ctx.input(|i| {
            if i.key_pressed(Key::ArrowLeft) {
                d.x -= step;
            }
            if i.key_pressed(Key::ArrowRight) {
                d.x += step;
            }
            if i.key_pressed(Key::ArrowUp) {
                d.y -= step;
            }
            if i.key_pressed(Key::ArrowDown) {
                d.y += step;
            }
        });
        if d != egui::Vec2::ZERO
            && let Sel::Comp(p) = self.sel.clone()
            && let Some(c) = self.form.get_mut(&p)
        {
            if resize {
                c.width = (c.width + d.x).max(4.0);
                c.height = (c.height + d.y).max(4.0);
            } else {
                c.left += d.x;
                c.top += d.y;
            }
        }
    }

    // ------------------------------------------------------------------ aperçu

    pub fn toggle_preview(&mut self) {
        if self.preview.is_some() {
            self.preview = None;
            self.preview_src = None;
            self.msg("Aperçu fermé.");
        } else {
            self.start_preview();
            self.msg("Aperçu lancé (F9 pour fermer). Les événements s'affichent ici.");
        }
    }

    fn start_preview(&mut self) {
        let mut host = FormHost::new(self.form.clone());
        host.registry = Some(self.registry.clone());
        self.preview = Some(host);
        self.preview_src = Some(self.form.clone());
    }

    fn preview_ui(&mut self, ctx: &egui::Context) {
        // aperçu live : reconstruit quand la conception change
        if self.preview.is_some() && self.preview_src.as_ref() != Some(&self.form) {
            self.start_preview();
        }
        let Some(host) = self.preview.as_mut() else { return };
        let mut events = Vec::new();
        let mut close = false;
        let title = format!("Aperçu - {}", host.form.caption);
        let size = [host.form.width, host.form.height];
        let visuals = crate::designer::form_visuals(host.form.theme);
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("uidecraft-apercu"),
            egui::ViewportBuilder::default().with_title(title).with_inner_size(size).with_icon(std::sync::Arc::new(theme::icon())),
            |ui, _class| {
                ui.style_mut().visuals = visuals.clone();
                egui::CentralPanel::default().frame(egui::Frame::new().fill(visuals.panel_fill)).show(ui, |ui| {
                    events = host.show(ui);
                });
                if ui.input(|i| i.viewport().close_requested()) {
                    close = true;
                }
            },
        );
        for e in events {
            let handler = if e.component == self.form.name {
                self.form.events.get(&e.event).cloned()
            } else {
                self.form.component(&e.component).and_then(|c| c.events.get(&e.event).cloned())
            };
            let arg = if e.arg.is_empty() { String::new() } else { format!("({:?})", e.arg) };
            match handler {
                Some(h) => self.msg(format!("▶ {}.{}{arg} → {h}()", e.component, e.event)),
                None => self.msg(format!("· {}.{}{arg} (pas de gestionnaire)", e.component, e.event)),
            }
        }
        if close {
            self.preview = None;
            self.preview_src = None;
            self.msg("Aperçu fermé.");
        }
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if let Some(p) = &self.project {
                ui.label(RichText::new(format!("🗂 {} v{}", p.package, p.version)).color(theme::LILAS));
                ui.separator();
            }
            let file = self.path.as_ref().map_or("(sans nom)".to_owned(), |p| p.display().to_string());
            ui.label(format!("{}{}", file, if self.dirty() { " •" } else { "" }));
            ui.separator();
            match self.selected() {
                Some(c) => {
                    ui.label(format!("{} : {}  [{:.0}, {:.0}  {:.0} × {:.0}]  {}", c.name, c.kind, c.left, c.top, c.width, c.height, c.align.label()))
                }
                None => ui.label(format!("{} : fiche  {:.0} × {:.0}", self.form.name, self.form.width, self.form.height)),
            };
            if let Some(p) = self.pointer_form {
                ui.separator();
                ui.label(format!("x {:.0}  y {:.0}", p.x, p.y));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("Espace : {}", self.settings.workspace)).small().weak());
            });
        });
    }

    pub fn log_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.small_button("Effacer").clicked() {
                self.log.clear();
            }
            if ui.small_button("Copier").clicked() {
                ui.ctx().copy_text(self.log.join("\n"));
            }
        });
        egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink(false).show(ui, |ui| {
            for l in &self.log {
                let col = if l.starts_with('⚠') {
                    egui::Color32::from_rgb(250, 140, 120)
                } else if l.starts_with('▶') {
                    theme::LILAS
                } else {
                    ui.visuals().text_color()
                };
                ui.label(RichText::new(l).monospace().size(12.0).color(col));
            }
        });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(action) = self.pending.clone() {
            let mut choice: Option<u8> = None;
            egui::Modal::new(egui::Id::unique("enregistrer?")).show(ctx, |ui| {
                ui.heading("Modifications non enregistrées");
                let what = if self.project.is_some() { "du projet" } else { "de la fiche" };
                ui.label(format!("Enregistrer les modifications {what} {} ?", self.form.name));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Enregistrer").clicked() {
                        choice = Some(0);
                    }
                    if ui.button("Ne pas enregistrer").clicked() {
                        choice = Some(1);
                    }
                    if ui.button("Annuler").clicked() {
                        choice = Some(2);
                    }
                });
            });
            match choice {
                Some(0) => {
                    self.pending = None;
                    if self.save() {
                        self.run_pending(action);
                    }
                }
                Some(1) => {
                    self.pending = None;
                    self.saved = self.form.clone();
                    self.saved_project = self.project.clone();
                    self.run_pending(action);
                }
                Some(_) => self.pending = None,
                None => {}
            }
        }
        if self.ws_save_prompt {
            let mut done = None;
            egui::Modal::new(egui::Id::unique("espace?")).show(ctx, |ui| {
                ui.heading("Enregistrer l'espace de travail");
                ui.label("Disposition des fenêtres d'outils, fenêtres séparées et position sur les écrans.");
                ui.add_space(6.0);
                let r = ui.add(egui::TextEdit::singleline(&mut self.ws_new_name).hint_text("nom, ex. Conception, Deux écrans…"));
                r.request_focus();
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Enregistrer").clicked() || (r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
                        done = Some(true);
                    }
                    if ui.button("Annuler").clicked() {
                        done = Some(false);
                    }
                });
            });
            if let Some(ok) = done {
                self.ws_save_prompt = false;
                if ok {
                    let n = self.ws_new_name.trim().to_owned();
                    self.save_workspace(&n);
                }
            }
        }
    }
}

impl eframe::App for IdeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.applied_dark != Some(self.settings.dark) {
            theme::apply(&ctx, self.settings.dark);
            self.applied_dark = Some(self.settings.dark);
        }
        if let Some(s) = self.import_settings.take() {
            let layout = s.layout.clone();
            self.settings = s;
            self.ws_names = config::workspace_names();
            self.apply_layout(&ctx, layout);
            self.applied_dark = None;
        }
        // fermeture de la fenêtre : demander s'il faut enregistrer, et sauver la disposition
        if ctx.input(|i| i.viewport().close_requested()) {
            self.autosave(&ctx, true);
            if !self.allow_close && self.dirty() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pending = Some(Pending::Quit);
            }
        }
        if self.allow_close {
            self.autosave(&ctx, true);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.track_main_window(&ctx);
        self.shortcuts(&ctx);

        let name = match (&self.project, &self.path) {
            (Some(p), _) => format!("{}.{}", p.package, project::EXT),
            (None, Some(p)) => p.file_name().map_or("(sans nom)".into(), |n| n.to_string_lossy().to_string()),
            (None, None) => "(sans nom)".into(),
        };
        let title = format!("UIdeCraft {} - {}{}", crate::about::version(), name, if self.dirty() { " •" } else { "" });
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));

        egui::Panel::top("ruban").show(ui, |ui| self.ribbon_ui(ui));
        egui::Panel::bottom("etat").exact_size(24.0).show(ui, |ui| self.status_bar(ui));
        self.docked_ui(ui);
        let central = egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::fond(self.settings.dark))).show(ui, |ui| self.designer(ui));
        self.dock.central = central.response.rect;

        self.preview_ui(&ctx);
        self.floating_ui(&ctx);
        self.dock_drag_ui(&ctx);
        self.options_window(&ctx);
        self.project_window(&ctx);
        self.dialogs(&ctx);
        self.apply_dock_actions();
        self.track_history(&ctx);
        self.autosave(&ctx, false);
    }
}
