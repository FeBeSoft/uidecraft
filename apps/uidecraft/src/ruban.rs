//! Ruban de UIdeCraft : barre d'accès rapide, bouton d'espace de travail, onglets.
//! Remplace l'ancienne barre de menus + barre d'outils.

use crate::app::{IdeApp, Pending, Sel};
use crate::project;
use crate::workspace::{Layout, Tool};
use eframe::egui::{self, RichText, Ui};
use uidecraft_runtime::ribbon::{self, RibbonButton as B, RibbonGroup as G, RibbonLead, RibbonTab as T};

fn tool_icon(t: Tool) -> &'static str {
    match t {
        Tool::Structure => "structure",
        Tool::Inspecteur => "inspector",
        Tool::Palette => "palette",
        Tool::Messages => "messages",
    }
}

impl IdeApp {
    fn workspace_menu(&self) -> Vec<B> {
        let mut m: Vec<B> =
            self.ws_names.iter().map(|n| B::new(format!("ws:{n}"), n.clone(), "workspace").checked(*n == self.settings.workspace)).collect();
        m.push(B::separator());
        m.push(B::new("ws-save", "Enregistrer la disposition…", "save"));
        m.push(B::new("ws-origin", "Disposition d'origine", "reload"));
        m.push(B::new("ws-manage", "Gérer les espaces…", "options"));
        m
    }

    fn file_menu(&self) -> Vec<B> {
        let mut m = vec![
            B::new("new", "Nouvelle fiche   Ctrl+N", "new"),
            B::new("new-project", "Nouveau projet…", "project"),
            B::new("open", "Ouvrir…   Ctrl+O", "open"),
        ];
        if !self.settings.recent.is_empty() {
            m.push(B::separator());
            for (i, p) in self.settings.recent.iter().enumerate().take(8) {
                let icon = if p.extension().is_some_and(|e| e == project::EXT) { "project" } else { "new" };
                let name = p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().to_string());
                m.push(B::new(format!("recent:{i}"), name, icon).tip(p.display().to_string()));
            }
        }
        m.push(B::separator());
        m.push(B::new("save", "Enregistrer   Ctrl+S", "save"));
        m.push(B::new("save-as", "Enregistrer la fiche sous…", "save-as"));
        m.push(B::separator());
        m.push(B::new("quit", "Quitter", "exit"));
        m
    }

    fn ribbon_tabs(&self) -> Vec<T> {
        let has = matches!(self.sel, Sel::Comp(_));
        let preview = self.preview.is_some();
        let run = B::new("preview", if preview { "Fermer\nl'aperçu" } else { "Aperçu" }, if preview { "stop" } else { "play" })
            .tip("Aperçu live de la fiche (F9)")
            .checked(preview);

        let accueil = T::new("Accueil")
            .group(G::new("Presse-papiers").large(B::new("paste", "Coller", "paste").enabled(self.clipboard.is_some()).tip("Ctrl+V")).small(vec![
                B::new("cut", "Couper", "cut").enabled(has).tip("Ctrl+X"),
                B::new("copy", "Copier", "copy").enabled(has).tip("Ctrl+C"),
                B::new("duplicate", "Dupliquer", "duplicate").enabled(has).tip("Ctrl+D"),
            ]))
            .group(G::new("Édition").small(vec![
                B::new("undo", "Annuler", "undo").enabled(!self.undo.is_empty()).tip("Ctrl+Z"),
                B::new("redo", "Rétablir", "redo").enabled(!self.redo.is_empty()).tip("Ctrl+Y"),
                B::new("delete", "Supprimer", "delete").enabled(has).tip("Suppr"),
            ]))
            .group(G::new("Disposition").small(vec![
                B::new("front", "Premier plan", "front").enabled(has),
                B::new("back", "Arrière-plan", "back").enabled(has),
                B::new("parent", "Parent", "parent").enabled(has).tip("Échap"),
            ]))
            .group(
                G::new("Concepteur")
                    .large(B::new("grid", "Grille", "grid").checked(self.settings.show_grid))
                    .large(B::new("snap", "Aligner", "magnet").checked(self.settings.snap).tip("Aligner sur la grille"))
                    .launcher("opt-designer"),
            )
            .group(G::new("Exécuter").large(run).large(B::new("generate", "Générer", "build").tip("Générer le projet Cargo (Ctrl+G)")));

        // une catégorie de la palette = un groupe
        let mut comps =
            T::new("Composants").group(G::new("Outil").large(B::new("select", "Sélection", "parent").checked(self.tool.is_none()).tip("Échap")));
        for cat in self.registry.categories() {
            let list: Vec<B> = self
                .registry
                .defs()
                .iter()
                .filter(|d| d.category == cat)
                .map(|d| {
                    B::new(format!("comp:{}", d.kind), d.kind.clone(), d.kind.clone())
                        .checked(self.tool.as_deref() == Some(d.kind.as_str()))
                        .tip(d.description.clone())
                })
                .collect();
            comps = comps.group(G::new(cat).small(list));
        }

        let mut projet =
            T::new("Projet").group(G::new("Projet").large(B::new("project", "Options\ndu projet", "project").tip("Ctrl+Maj+F11"))).group(
                G::new("Construire")
                    .large(B::new("generate", "Générer", "build").tip("Ctrl+G"))
                    .large(B::new("run", "Compiler\net lancer", "play").tip("cargo run")),
            );
        if self.project_dir.is_some() {
            projet = projet.group(G::new("Dossier").large(B::new("folder", "Ouvrir\nle dossier", "folder")));
        }

        let affichage = T::new("Affichage")
            .group(
                G::new("Fenêtres")
                    .small(
                        Tool::ALL
                            .iter()
                            .map(|t| B::new(format!("tool:{}", t.title()), t.title(), tool_icon(*t)).checked(self.settings.layout.visible(*t)))
                            .collect(),
                    )
                    .launcher("ws-manage"),
            )
            .group(G::new("Espaces de travail").large(B::new("ws-menu", "Espaces", "workspace").menu(self.workspace_menu())).large(B::new(
                "ws-save",
                "Enregistrer\nla disposition",
                "save",
            )))
            .group(
                G::new("Thème").large(
                    B::new("dark", if self.settings.dark { "Sombre" } else { "Clair" }, "theme")
                        .checked(self.settings.dark)
                        .tip("Bascule clair / sombre"),
                ),
            );

        let outils = T::new("Outils")
            .group(G::new("Réglages").large(B::new("options", "Options", "options").tip("Ctrl+,")))
            .group(G::new("Composants perso").large(B::new("reload", "Recharger", "reload")).large(B::new(
                "plugins",
                "Dossier\ndes plugins",
                "plugin",
            )))
            .group(G::new("Aide").large(B::new("keys", "Raccourcis", "keyboard")).large(B::new("about", "À propos", "info")));

        vec![accueil, comps, projet, affichage, outils]
    }

    /// Barre d'accès rapide + ruban, en haut de la fenêtre.
    pub fn ribbon_ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let mut state = std::mem::take(&mut self.settings.ribbon);
        let mut cmd = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let quick = vec![
                B::new("file", "Fichier", "").menu(self.file_menu()),
                B::separator(),
                B::new("new", "Nouvelle fiche (Ctrl+N)", "new"),
                B::new("open", "Ouvrir (Ctrl+O)", "open"),
                B::new("save", "Enregistrer (Ctrl+S)", "save"),
                B::separator(),
                B::new("undo", "Annuler (Ctrl+Z)", "undo").enabled(!self.undo.is_empty()),
                B::new("redo", "Rétablir (Ctrl+Y)", "redo").enabled(!self.redo.is_empty()),
            ];
            cmd = ribbon::quick_bar(ui, &mut state, &quick);
            if let Some(t) = &self.tool {
                ui.separator();
                ui.label(RichText::new(format!("Outil : {t}  (clic sur la fiche, Échap pour annuler)")).color(crate::theme::ACCENT));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let help = vec![B::new("about", "À propos", "help"), B::new("options", "Options (Ctrl+,)", "gear")];
                if let Some(c) = ribbon::quick_bar(ui, &mut state, &help) {
                    cmd = Some(c);
                }
            });
        });
        let lead =
            RibbonLead { icon: "workspace".into(), title: self.settings.workspace.clone(), subtitle: "Espace".into(), menu: self.workspace_menu() };
        let tabs = self.ribbon_tabs();
        if let Some(c) = ribbon::show(ui, &mut state, Some(&lead), &tabs) {
            cmd = Some(c);
        }
        ui.add_space(2.0);
        self.settings.ribbon = state;
        if let Some(c) = cmd {
            self.ribbon_cmd(&ctx, &c);
        }
    }

    fn ribbon_cmd(&mut self, ctx: &egui::Context, id: &str) {
        if let Some(n) = id.strip_prefix("ws:") {
            self.load_workspace(ctx, n);
            return;
        }
        if let Some(i) = id.strip_prefix("recent:").and_then(|s| s.parse::<usize>().ok()) {
            if let Some(p) = self.settings.recent.get(i).cloned() {
                self.request(Pending::Open(Some(p)));
            }
            return;
        }
        if let Some(k) = id.strip_prefix("comp:") {
            self.tool = if self.tool.as_deref() == Some(k) { None } else { Some(k.to_owned()) };
            return;
        }
        if let Some(t) = id.strip_prefix("tool:").and_then(|n| Tool::ALL.into_iter().find(|t| t.title() == n)) {
            if self.settings.layout.visible(t) {
                self.settings.layout.remove(t);
            } else {
                self.settings.layout.show(t);
            }
            return;
        }
        match id {
            "new" => self.request(Pending::New),
            "new-project" => self.request(Pending::NewProject),
            "open" => self.request(Pending::Open(None)),
            "save" => {
                self.save();
            }
            "save-as" => {
                self.save_as();
            }
            "quit" => self.request(Pending::Quit),
            "undo" => self.do_undo(),
            "redo" => self.do_redo(),
            "cut" => self.cut_selected(),
            "copy" => {
                self.copy_selected();
            }
            "paste" => self.paste(),
            "duplicate" => self.duplicate(),
            "delete" => self.delete_selected(),
            "front" => self.reorder(true),
            "back" => self.reorder(false),
            "parent" => self.select_parent(),
            "grid" => self.settings.show_grid = !self.settings.show_grid,
            "snap" => self.settings.snap = !self.settings.snap,
            "opt-designer" => self.open_options("concepteur", 0),
            "preview" => self.toggle_preview(),
            "generate" => self.generate(),
            "run" => self.cargo_run(),
            "select" => self.tool = None,
            "project" => self.project_open = true,
            "folder" => {
                if let Some(d) = self.project_dir.clone() {
                    self.open_folder(&d);
                }
            }
            "ws-save" => {
                self.ws_new_name = self.settings.workspace.clone();
                self.ws_save_prompt = true;
            }
            "ws-origin" => self.apply_layout(ctx, Layout::default()),
            "ws-manage" => self.open_options("espaces", 0),
            "dark" => self.settings.dark = !self.settings.dark,
            "options" => self.open_options("general", 0),
            "reload" => self.reload_plugins(),
            "plugins" => match crate::plugins::search_dirs(self.path.as_deref()).into_iter().next() {
                Some(d) => self.open_folder(&d),
                None => self.msg("⚠ aucun dossier « components » trouvé (à côté de l'exécutable ou de la fiche)."),
            },
            "keys" => self.open_options("raccourcis", 0),
            "about" => self.open_options("about", 0),
            _ => self.msg(format!("⚠ commande du ruban inconnue : {id}")),
        }
    }
}
