//! Fenêtres « Options » (environnement) et « Projet », sur le modèle de GraveoCraft.

use crate::a_propos;
use crate::about;
use crate::app::IdeApp;
use crate::config;
use crate::theme;
use crate::widgets::{PageDef, orow, paged, path_row, toggle};
use eframe::egui::{self, RichText, Ui};

pub const OPTION_PAGES: &[PageDef] = &[
    PageDef {
        key: "general",
        group: "Application",
        name: "Général",
        icon: "⚙",
        desc: "Comportement général de l'IDE.",
        tabs: &["Interface", "Démarrage"],
    },
    PageDef {
        key: "concepteur",
        group: "Application",
        name: "Concepteur",
        icon: "▦",
        desc: "Grille et comportement de la fiche en conception.",
        tabs: &["Grille", "Comportement"],
    },
    PageDef {
        key: "generation",
        group: "Application",
        name: "Génération",
        icon: "🛠",
        desc: "Projets Cargo produits par UIdeCraft.",
        tabs: &["Runtime", "Après génération"],
    },
    PageDef {
        key: "espaces",
        group: "Application",
        name: "Espaces de travail",
        icon: "▣",
        desc: "Dispositions des fenêtres d'outils, comme les bureaux de Delphi 7.",
        tabs: &["Espaces"],
    },
    PageDef {
        key: "fichiers",
        group: "Application",
        name: "Fichiers et dossiers",
        icon: "📂",
        desc: "Emplacements et fichiers de configuration d'UIdeCraft.",
        tabs: &["Dossiers", "Configuration"],
    },
    PageDef {
        key: "composants",
        group: "Application",
        name: "Composants perso",
        icon: "⚙",
        desc: "Composants déclarés dans des fichiers .toml.",
        tabs: &["Composants"],
    },
    PageDef { key: "journal", group: "Application", name: "Journal", icon: "📝", desc: "Conservation des messages.", tabs: &["Journal"] },
    PageDef { key: "raccourcis", group: "Application", name: "Raccourcis", icon: "⌨", desc: "Touches du clavier.", tabs: &["Clavier"] },
    PageDef {
        key: "about",
        group: "Aide",
        name: "À propos",
        icon: "❓",
        desc: "",
        tabs: &a_propos::ONGLETS,
    },
];

pub const PROJECT_PAGES: &[PageDef] = &[
    PageDef {
        key: "application",
        group: "Projet",
        name: "Application",
        icon: "🖼",
        desc: "Titre, description et icône de l'exécutable.",
        tabs: &["Application", "Fiches"],
    },
    PageDef {
        key: "version",
        group: "Projet",
        name: "Version",
        icon: "🔢",
        desc: "Écrites dans Cargo.toml et dans les ressources de l'exe Windows.",
        tabs: &["Version"],
    },
    PageDef {
        key: "generation",
        group: "Projet",
        name: "Génération",
        icon: "🛠",
        desc: "Paquet Cargo et dépendance au runtime.",
        tabs: &["Génération"],
    },
    PageDef {
        key: "compilation",
        group: "Projet",
        name: "Compilation",
        icon: "▶",
        desc: "Exécuter > Générer, compiler et lancer.",
        tabs: &["Compilation"],
    },
    PageDef {
        key: "fichier",
        group: "Fichier",
        name: "Fichier projet",
        icon: "💾",
        desc: "Le fichier .uideproj (comme le .dpr de Delphi).",
        tabs: &["Fichier"],
    },
];

const KEYS: &[(&str, &str)] = &[
    ("Ctrl N", "Nouvelle fiche"),
    ("Ctrl O", "Ouvrir une fiche ou un projet"),
    ("Ctrl S", "Enregistrer"),
    ("Ctrl G", "Générer le projet"),
    ("F9", "Aperçu live"),
    ("Ctrl Maj F11", "Options du projet"),
    ("Ctrl ,", "Options"),
    ("Ctrl Z / Ctrl Y", "Annuler / rétablir"),
    ("Ctrl X / C / V", "Couper / copier / coller"),
    ("Ctrl D", "Dupliquer"),
    ("Suppr", "Supprimer le composant"),
    ("Flèches", "Déplacer de 1 px (Ctrl : d'un pas de grille)"),
    ("Maj flèches", "Redimensionner"),
    ("Échap", "Annuler l'outil ou sélectionner le parent"),
    ("Maj clic", "Poser un composant en gardant l'outil"),
    ("Double-clic barre d'outil", "Détacher / ré-ancrer la fenêtre d'outil"),
];

fn shown_key(key: &str) -> egui::Id {
    egui::Id::unique(("fenetre-ouverte", key.to_owned()))
}

/// Fenêtre d'options ou de projet : centrée sur l'application à chaque ouverture.
fn window<'a>(ctx: &egui::Context, key: &'static str, title: &str, open: &'a mut bool) -> egui::Window<'a> {
    let key = shown_key(key);
    let was_shown = ctx.data_mut(|d| d.get_temp::<bool>(key)).unwrap_or(false);
    ctx.data_mut(|d| d.insert_temp(key, true));
    let wid = egui::Id::unique(("fenetre", key));
    let w = egui::Window::new(title.to_owned())
        .id(wid)
        .open(open)
        .default_size([920.0, 600.0])
        .min_size([700.0, 420.0])
        .collapsible(false)
        .resizable(true);
    if was_shown {
        return w;
    }
    // taille connue (fenêtre déjà ouverte) ou taille par défaut, puis centrage sur l'application
    let area = ctx.content_rect();
    let size = ctx.memory(|m| m.area_rect(wid)).map_or(egui::vec2(920.0, 600.0), |r| r.size()).min(area.size());
    w.current_pos((area.center() - size / 2.0).max(area.min))
}

/// À appeler quand la fenêtre est fermée, pour la recentrer à la prochaine ouverture.
fn window_closed(ctx: &egui::Context, key: &str) {
    ctx.data_mut(|d| d.insert_temp(shown_key(key), false));
}

impl IdeApp {
    pub fn options_window(&mut self, ctx: &egui::Context) {
        if !self.options_open {
            window_closed(ctx, "options");
            return;
        }
        let mut open = true;
        let mut page = self.opt_page;
        let mut tab = self.opt_tab;
        let mut fermer = false;
        window(ctx, "options", "Options", &mut open).show(ctx, |ui| {
            ui.set_min_height(520.0);
            fermer = paged(ui, OPTION_PAGES, &mut page, &mut tab, |ui, p, t| self.option_body(ui, p, t));
        });
        self.opt_page = page;
        self.opt_tab = tab;
        self.options_open = open && !fermer;
    }

    fn option_body(&mut self, ui: &mut Ui, page: &str, tab: &str) {
        let s = &mut self.settings;
        match (page, tab) {
            ("general", "Interface") => {
                orow(ui, "Thème", "Couleurs de l'IDE (la fiche garde son propre thème, réglé dans ses propriétés).", |ui| {
                    egui::ComboBox::from_id_salt("theme-ide").selected_text(if s.dark { "Sombre" } else { "Clair" }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut s.dark, true, "Sombre");
                        ui.selectable_value(&mut s.dark, false, "Clair");
                    });
                });
                orow(ui, "Auteur par défaut", "Proposé dans les nouveaux projets (Projet > Version).", |ui| {
                    ui.add(egui::TextEdit::singleline(&mut s.default_author).desired_width(220.0));
                });
            }
            ("general", "Démarrage") => {
                orow(ui, "Restaurer l'espace de travail", "Disposition des fenêtres d'outils et position des fenêtres sur les écrans.", |ui| {
                    toggle(ui, &mut s.restore_workspace);
                });
                orow(ui, "Rouvrir le dernier projet ou la dernière fiche", "Sinon, la fiche de démonstration s'ouvre.", |ui| {
                    toggle(ui, &mut s.reopen_last);
                });
            }
            ("concepteur", "Grille") => {
                orow(ui, "Afficher la grille", "Points sur la fiche en conception.", |ui| {
                    toggle(ui, &mut s.show_grid);
                });
                orow(ui, "Aligner sur la grille", "Déplacements et redimensionnements par pas de grille.", |ui| {
                    toggle(ui, &mut s.snap);
                });
                orow(ui, "Pas de la grille", "En pixels.", |ui| {
                    egui::ComboBox::from_id_salt("pas").selected_text(format!("{}", s.grid)).show_ui(ui, |ui| {
                        for g in [4.0, 5.0, 8.0, 10.0, 16.0] {
                            ui.selectable_value(&mut s.grid, g, format!("{g}"));
                        }
                    });
                });
            }
            ("concepteur", "Comportement") => {
                orow(ui, "Palette en accordéon", "Un seul onglet de composants ouvert à la fois : cliquer un titre referme les autres.", |ui| {
                    toggle(ui, &mut s.palette_accordion);
                });
                orow(ui, "Garder l'outil après un dépôt", "Pour poser plusieurs composants de suite. Maj + clic inverse ce réglage.", |ui| {
                    toggle(ui, &mut s.keep_tool);
                });
                orow(
                    ui,
                    "Double-clic : créer l'événement principal",
                    "Comme Delphi : OnClick d'un bouton, OnChange d'une zone de saisie...",
                    |ui| {
                        toggle(ui, &mut s.dblclick_event);
                    },
                );
            }
            ("generation", "Runtime") => {
                let def = uidecraft_codegen::default_runtime_dep();
                orow(
                    ui,
                    "Dépendance uidecraft-runtime",
                    &format!("Ligne TOML de Cargo.toml. Vide : {def}\nUn projet peut la remplacer (Projet > Génération)."),
                    |ui| {
                        if ui.button("Par défaut").clicked() {
                            s.runtime_dep.clear();
                        }
                        ui.add(egui::TextEdit::singleline(&mut s.runtime_dep).desired_width(200.0).hint_text("(automatique)"));
                    },
                );
            }
            ("generation", "Après génération") => {
                orow(ui, "Ouvrir le dossier du projet", "Dans l'Explorateur, après chaque génération.", |ui| {
                    toggle(ui, &mut s.open_folder_after_gen);
                });
            }
            ("espaces", _) => self.workspaces_page(ui),
            ("fichiers", "Dossiers") => {
                let mut to_open = Vec::new();
                if path_row(ui, "Réglages", "reglages.ron", &config::config_dir()) {
                    to_open.push(config::config_dir());
                }
                if path_row(ui, "Espaces de travail", "Un fichier .ron par espace.", &config::workspaces_dir()) {
                    to_open.push(config::workspaces_dir());
                }
                for d in crate::plugins::search_dirs(self.path.as_deref()) {
                    if path_row(ui, "Composants perso", "Fichiers .toml.", &d) {
                        to_open.push(d.clone());
                    }
                }
                if let Some(d) = self.project_dir.clone()
                    && path_row(ui, "Projet en cours", "", &d)
                {
                    to_open.push(d);
                }
                for d in to_open {
                    let _ = std::fs::create_dir_all(&d);
                    self.open_folder(&d);
                }
            }
            ("fichiers", "Configuration") => {
                let mut export = false;
                let mut import = false;
                orow(ui, "Exporter la configuration", "Réglages et espaces de travail dans un seul fichier (sauvegarde, autre PC).", |ui| {
                    export = ui.button("Exporter…").clicked();
                });
                orow(ui, "Importer une configuration", "Remplace les réglages actuels et ajoute les espaces de travail du fichier.", |ui| {
                    import = ui.button("Importer…").clicked();
                });
                if export
                    && let Some(p) = rfd::FileDialog::new()
                        .set_file_name("uidecraft-configuration.ron")
                        .add_filter("Configuration UIdeCraft", &["ron"])
                        .save_file()
                {
                    match config::export_to(&p, &self.settings) {
                        Ok(()) => self.msg(format!("Configuration exportée : {}", p.display())),
                        Err(e) => self.msg(format!("⚠ Export impossible : {e}")),
                    }
                }
                if import && let Some(p) = rfd::FileDialog::new().add_filter("Configuration UIdeCraft", &["ron"]).pick_file() {
                    match config::import_from(&p) {
                        Ok(s) => {
                            self.import_settings = Some(s);
                            self.msg(format!("Configuration importée : {}", p.display()));
                        }
                        Err(e) => self.msg(format!("⚠ Import impossible : {e}")),
                    }
                }
            }
            ("composants", _) => {
                let mut reload = false;
                orow(ui, "Recharger", "Relit les fichiers .toml des dossiers de composants perso.", |ui| {
                    reload = ui.button("Recharger").clicked();
                });
                if self.plugin_files.is_empty() {
                    ui.label(RichText::new("Aucun fichier de composants perso trouvé.").weak());
                }
                for (f, kinds) in self.plugin_files.clone() {
                    orow(ui, &kinds.join(", "), &f.display().to_string(), |_| {});
                }
                if reload {
                    self.reload_plugins();
                }
            }
            ("journal", _) => {
                orow(ui, "Lignes conservées", "Les plus anciennes sont oubliées au-delà.", |ui| {
                    ui.label("lignes");
                    ui.add(egui::DragValue::new(&mut s.log_max).range(100..=100_000).speed(50));
                });
            }
            ("raccourcis", _) => {
                for (k, d) in KEYS {
                    orow(ui, d, "", |ui| {
                        ui.label(RichText::new(*k).monospace().color(theme::LILAS));
                    });
                }
            }
            ("about", t) => self.about_page(ui, t),
            _ => {}
        }
    }

    fn workspaces_page(&mut self, ui: &mut Ui) {
        let names = self.ws_names.clone();
        let mut load = None;
        let mut delete = None;
        for n in &names {
            let current = *n == self.settings.workspace;
            orow(ui, n, if current { "Espace en cours." } else { "" }, |ui| {
                if n != "Défaut" && ui.button("Supprimer").clicked() {
                    delete = Some(n.clone());
                }
                if ui.button("Charger").clicked() {
                    load = Some(n.clone());
                }
            });
        }
        let mut save = false;
        let mut reset = false;
        orow(ui, "Enregistrer la disposition actuelle", "Sous un nom existant (remplacé) ou nouveau.", |ui| {
            save = ui.button("Enregistrer").clicked();
            ui.add(egui::TextEdit::singleline(&mut self.ws_new_name).desired_width(160.0).hint_text("nom de l'espace"));
        });
        orow(ui, "Disposition d'origine", "Structure et inspecteur à gauche, palette à droite, messages en bas.", |ui| {
            reset = ui.button("Rétablir").clicked();
        });
        let ctx = ui.ctx().clone();
        if let Some(n) = load {
            self.load_workspace(&ctx, &n);
        }
        if let Some(n) = delete {
            self.delete_workspace(&n);
        }
        if save {
            let n = self.ws_new_name.trim().to_owned();
            self.save_workspace(&n);
        }
        if reset {
            self.apply_layout(&ctx, crate::workspace::Layout::default());
            self.msg("Disposition d'origine rétablie.");
        }
    }

    fn about_page(&mut self, ui: &mut Ui, tab: &str) {
        let onglet = a_propos::ONGLETS.iter().position(|o| *o == tab).unwrap_or(0);
        let images = self.about_images.get_or_insert_with(|| about::Textures::charger(ui.ctx()));
        about::afficher(ui, onglet, images, self.plugin_files.len());
    }

    // ------------------------------------------------------------------ fenêtre Projet

    pub fn project_window(&mut self, ctx: &egui::Context) {
        if !self.project_open {
            window_closed(ctx, "projet");
            return;
        }
        let mut open = true;
        let mut page = self.prj_page;
        let mut tab = self.prj_tab;
        let title = match &self.project {
            Some(p) => format!("Options du projet - {}", p.package),
            None => "Options du projet".to_owned(),
        };
        window(ctx, "projet", &title, &mut open).show(ctx, |ui| {
            ui.set_min_height(480.0);
            if self.project.is_none() {
                ui.add_space(20.0);
                ui.heading("Aucun projet ouvert");
                ui.label("Un projet regroupe la fiche, ses options (titre, version, icône...) et le projet Cargo généré, dans un fichier .uideproj.");
                ui.add_space(8.0);
                if ui.button("Créer le projet de cette fiche…").clicked() {
                    self.create_project_dialog();
                }
                if ui.button("Ouvrir un projet…").clicked() {
                    self.request(crate::app::Pending::Open(None));
                }
                return;
            }
            paged(ui, PROJECT_PAGES, &mut page, &mut tab, |ui, p, t| self.project_body(ui, p, t));
        });
        self.prj_page = page;
        self.prj_tab = tab;
        self.project_open = open;
    }

    fn project_body(&mut self, ui: &mut Ui, page: &str, tab: &str) {
        let dir = self.project_dir.clone();
        let default_dep = self.settings.effective_runtime_dep();
        let Some(p) = self.project.as_mut() else { return };
        match (page, tab) {
            ("application", "Application") => {
                orow(ui, "Titre", "Nom du produit dans les propriétés de l'exe.", |ui| {
                    ui.add(egui::TextEdit::singleline(&mut p.title).desired_width(240.0));
                });
                orow(ui, "Description", "Description du paquet et de l'exe.", |ui| {
                    ui.add(egui::TextEdit::singleline(&mut p.description).desired_width(240.0));
                });
                let mut browse = false;
                orow(ui, "Icône", "Fichier .ico, relatif au dossier du projet. Vide : icône par défaut.", |ui| {
                    browse = ui.button("Parcourir…").clicked();
                    ui.add(egui::TextEdit::singleline(&mut p.icon).desired_width(170.0));
                });
                if browse {
                    let mut d = rfd::FileDialog::new().add_filter("Icône Windows", &["ico"]);
                    if let Some(dir) = &dir {
                        d = d.set_directory(dir);
                    }
                    if let Some(f) = d.pick_file() {
                        p.icon = match dir.as_ref().and_then(|d| f.strip_prefix(d).ok()) {
                            Some(rel) => rel.to_string_lossy().replace('\\', "/"),
                            None => f.to_string_lossy().replace('\\', "/"),
                        };
                    }
                }
            }
            ("application", "Fiches") => {
                orow(ui, "Fiche principale", "Ouverte au démarrage de l'application.", |ui| {
                    egui::ComboBox::from_id_salt("fiche-principale").selected_text(&p.main_form).show_ui(ui, |ui| {
                        for f in p.forms.clone() {
                            ui.selectable_value(&mut p.main_form, f.clone(), f);
                        }
                    });
                });
                for f in &p.forms {
                    orow(ui, f, if *f == p.main_form { "fiche principale" } else { "" }, |_| {});
                }
                ui.label(RichText::new("Plusieurs fiches par projet : prévu dans une prochaine version.").weak().small());
            }
            ("version", _) => {
                let ok = crate::project::valid_version(&p.version);
                orow(ui, "Version", if ok { "Forme x.y.z (version sémantique)." } else { "⚠ Forme attendue : x.y.z, par exemple 0.1.0" }, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut p.version).desired_width(120.0));
                });
                orow(ui, "Auteur", "Champ authors de Cargo.toml, société dans les propriétés de l'exe.", |ui| {
                    ui.add(egui::TextEdit::singleline(&mut p.author).desired_width(240.0));
                });
                orow(ui, "Copyright", "Mention de droits de l'exe.", |ui| {
                    ui.add(egui::TextEdit::singleline(&mut p.copyright).desired_width(240.0));
                });
            }
            ("generation", _) => {
                let ok = uidecraft_runtime::model::is_identifier(&p.package.replace('-', "_"));
                orow(ui, "Nom du paquet Cargo", if ok { "Aussi le nom de l'exe." } else { "⚠ Lettres minuscules, chiffres, _ ou -" }, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut p.package).desired_width(200.0));
                });
                orow(ui, "Dépendance uidecraft-runtime", &format!("Vide : celle des Options ({default_dep})."), |ui| {
                    ui.add(egui::TextEdit::singleline(&mut p.runtime_dep).desired_width(220.0).hint_text("(Options)"));
                });
                if let Some(d) = &dir {
                    orow(ui, "Dossier du projet", &d.display().to_string(), |_| {});
                }
            }
            ("compilation", _) => {
                orow(ui, "Console en mode debug", "Fenêtre de console visible pour lire les println! ; jamais en release.", |ui| {
                    toggle(ui, &mut p.console_debug);
                });
                orow(ui, "Compiler en release", "Pour « Générer, compiler et lancer » : plus lent à compiler, plus rapide à l'usage.", |ui| {
                    toggle(ui, &mut p.release);
                });
            }
            ("fichier", _) => {
                let path = self.project_path.clone();
                let mut save = false;
                orow(ui, "Fichier projet", &path.as_ref().map_or("(pas encore enregistré)".to_owned(), |p| p.display().to_string()), |ui| {
                    save = ui.button("Enregistrer").clicked();
                });
                if save {
                    self.save_project();
                }
            }
            _ => {}
        }
    }
}
