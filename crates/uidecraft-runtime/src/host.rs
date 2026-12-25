//! `FormHost` : une fiche vivante, et l'API utilisée par le code de l'utilisateur
//! dans ses gestionnaires d'événements (équivalent de `Button1.Caption := ...`).

use crate::model::{Form, FormTheme, Value};
use crate::registry::Registry;
use crate::render::{CustomRenderer, Event, Placed, Renderer, render_list};
use eframe::egui::{self, Rect, Ui};
use std::collections::HashMap;

/// Résultat d'un rendu.
pub struct RenderOutput {
    pub events: Vec<Event>,
    pub placed: Vec<Placed>,
}

pub struct FormHost {
    pub form: Form,
    /// Rendus personnalisés par type de composant.
    pub custom: HashMap<String, CustomRenderer>,
    /// Catalogue (facultatif) : sert à reconnaître les conteneurs et couleurs des plugins.
    pub registry: Option<Registry>,
    /// Événements de la fiche à émettre au prochain rendu (OnCreate...).
    pending: Vec<Event>,
    /// Dialogues demandés par `execute`, ouverts au prochain rendu.
    exec: Vec<String>,
    /// Boîte de message affichée : (composant émetteur, titre, message, type, boutons).
    message: Option<MessageBox>,
    /// Menu contextuel ouvert : (PopupMenu, position).
    popup: Option<(String, egui::Pos2)>,
}

/// Boîte de message modale en cours d'affichage.
#[derive(Clone, Debug)]
struct MessageBox {
    /// Composant MessageDialog qui recevra OnClose (vide pour `show_message`).
    sender: String,
    title: String,
    text: String,
    kind: String,
    buttons: Vec<String>,
}

impl FormHost {
    pub fn new(form: Form) -> Self {
        let pending = vec![Event { component: form.name.clone(), event: "OnCreate".into(), arg: String::new() }];
        Self { form, custom: HashMap::new(), registry: None, pending, exec: Vec::new(), message: None, popup: None }
    }

    pub fn from_ron(src: &str) -> Result<Self, ron::error::SpannedError> {
        Ok(Self::new(Form::from_ron(src)?))
    }

    /// Remplace le rendu d'un type de composant (ou fournit celui d'un plugin).
    pub fn register_renderer(&mut self, kind: &str, f: impl Fn(&mut Ui, Rect, &mut crate::model::Component) -> Option<(String, String)> + 'static) {
        self.custom.insert(kind.to_owned(), Box::new(f));
    }

    /// Dessine la fiche dans `rect`.
    pub fn render(&mut self, ui: &mut Ui, rect: Rect, design: bool) -> RenderOutput {
        if !design {
            self.run_dialogs();
        }
        let mut r = Renderer::new(design);
        r.registry = self.registry.as_ref();
        r.custom = Some(&self.custom);
        let mut path = Vec::new();
        render_list(ui, &mut self.form.children, rect, &mut path, &mut r);
        let Renderer { mut events, placed, radio_checked, popup_target, .. } = r;
        // clic droit sur un composant qui a un PopupMenu
        if !design
            && let Some((menu, comp)) = popup_target
            && ui.input(|i| i.pointer.secondary_clicked())
            && self.form.component(&menu).is_some_and(|c| c.kind == "PopupMenu")
        {
            let pos = ui.input(|i| i.pointer.interact_pos()).unwrap_or_default();
            self.set(&menu, "PopupComponent", Value::Text(comp.clone()));
            self.popup = Some((menu.clone(), pos));
            events.push(Event { component: menu, event: "OnPopup".into(), arg: comp });
        }
        // Exclusivité des boutons radio d'un même groupe.
        // (et des SpeedButton d'un même GroupIndex, notés « speed:N »)
        for (name, group) in radio_checked {
            let speed = group.strip_prefix("speed:").and_then(|g| g.parse::<i64>().ok());
            let others: Vec<String> = self
                .form
                .all()
                .iter()
                .filter(|c| c.name != name)
                .filter(|c| match speed {
                    Some(g) => c.kind == "SpeedButton" && c.i64("GroupIndex", 0) == g && c.bool("Down", false),
                    None => c.kind == "RadioButton" && c.text("Group") == group && c.bool("Checked", false),
                })
                .map(|c| c.name.clone())
                .collect();
            let prop = if speed.is_some() { "Down" } else { "Checked" };
            for o in others {
                self.set(&o, prop, Value::Bool(false));
            }
        }
        if !design {
            if let Some(e) = self.popup_ui(ui.ctx()) {
                events.push(e);
            }
            self.message_ui(ui.ctx());
            let mut all = std::mem::take(&mut self.pending);
            all.append(&mut events);
            events = all;
        }
        RenderOutput { events, placed }
    }

    /// Dessine la fiche en occupant tout l'espace disponible de `ui`.
    pub fn show(&mut self, ui: &mut Ui) -> Vec<Event> {
        let rect = ui.available_rect_before_wrap();
        self.render(ui, rect, false).events
    }

    pub fn apply_theme(&self, ctx: &egui::Context) {
        ctx.set_theme(match self.form.theme {
            FormTheme::Sombre => egui::Theme::Dark,
            FormTheme::Clair => egui::Theme::Light,
        });
    }

    // ------------------------------------------------------------ dialogues

    /// Ouvre un dialogue (OpenDialog, SaveDialog, SelectDirDialog, MessageDialog), comme
    /// `OpenDialog1.Execute` en Delphi. Le résultat arrive par l'événement OnClose
    /// (chemin choisi ou bouton cliqué) ou OnCancel.
    pub fn execute(&mut self, name: &str) {
        self.exec.push(name.to_owned());
    }

    /// Affiche une boîte d'information simple (sans composant, sans événement).
    pub fn show_message(&mut self, title: &str, text: &str) {
        self.message = Some(MessageBox {
            sender: String::new(),
            title: title.into(),
            text: text.into(),
            kind: "Information".into(),
            buttons: vec!["OK".into()],
        });
    }

    /// Fichier (ou dossier) choisi par le dernier dialogue.
    pub fn file_name(&self, name: &str) -> String {
        self.form.component(name).map(|c| c.text("FileName")).unwrap_or_default()
    }

    fn emit_later(&mut self, component: &str, event: &str, arg: impl Into<String>) {
        self.pending.push(Event { component: component.into(), event: event.into(), arg: arg.into() });
    }

    fn run_dialogs(&mut self) {
        for name in std::mem::take(&mut self.exec) {
            let Some(c) = self.form.component(&name).cloned() else { continue };
            let start_dir = {
                let d = c.text("InitialDir");
                let f = c.text("FileName");
                if !d.is_empty() {
                    Some(std::path::PathBuf::from(d))
                } else {
                    std::path::Path::new(&f).parent().filter(|p| p.is_dir()).map(std::path::Path::to_path_buf)
                }
            };
            let mut dlg = rfd::FileDialog::new().set_title(c.text("Title"));
            if let Some(d) = start_dir {
                dlg = dlg.set_directory(d);
            }
            for line in c.text("Filter").lines() {
                let (label, exts) = line.split_once('|').unwrap_or((line, "*"));
                let exts: Vec<&str> = exts.split(';').map(str::trim).filter(|e| !e.is_empty()).map(|e| e.trim_start_matches("*.")).collect();
                if !exts.is_empty() {
                    dlg = dlg.add_filter(label.trim(), &exts);
                }
            }
            let result: Option<String> = match c.kind.as_str() {
                "OpenDialog" if c.bool("MultiSelect", false) => {
                    dlg.pick_files().map(|v| v.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(";"))
                }
                "OpenDialog" => dlg.pick_file().map(|p| p.display().to_string()),
                "SaveDialog" => {
                    let f = c.text("FileName");
                    let base = std::path::Path::new(&f).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(f);
                    dlg.set_file_name(base).save_file().map(|p| p.display().to_string())
                }
                "SelectDirDialog" => dlg.pick_folder().map(|p| p.display().to_string()),
                "MessageDialog" => {
                    let buttons = c.text("Buttons").split(';').map(|b| b.trim().to_owned()).filter(|b| !b.is_empty()).collect::<Vec<_>>();
                    self.message = Some(MessageBox {
                        sender: name.clone(),
                        title: c.text("Title"),
                        text: c.text("Message"),
                        kind: c.text("Kind"),
                        buttons: if buttons.is_empty() { vec!["OK".into()] } else { buttons },
                    });
                    continue;
                }
                _ => continue,
            };
            match result {
                Some(path) => {
                    self.set(&name, "FileName", Value::Text(path.clone()));
                    self.emit_later(&name, "OnClose", path);
                }
                None => self.emit_later(&name, "OnCancel", ""),
            }
        }
    }

    /// Composant sur lequel le PopupMenu `menu` a été ouvert (TPopupMenu.PopupComponent).
    pub fn popup_component(&self, menu: &str) -> String {
        self.form.component(menu).map(|c| c.text("PopupComponent")).unwrap_or_default()
    }

    fn popup_ui(&mut self, ctx: &egui::Context) -> Option<Event> {
        let (menu, pos) = self.popup.clone()?;
        let items = self.form.component(&menu).map(|c| c.text("Items")).unwrap_or_default();
        // éléments et sous-menus (« Menu>Élément »), dans l'ordre d'apparition
        let mut top: Vec<(String, Vec<String>)> = Vec::new();
        for line in items.lines().map(str::trim).filter(|l| !l.is_empty()) {
            match line.split_once('>') {
                Some((sub, it)) => match top.iter_mut().find(|(t, kids)| t == sub.trim() && !kids.is_empty()) {
                    Some((_, kids)) => kids.push(it.trim().to_owned()),
                    None => top.push((sub.trim().to_owned(), vec![it.trim().to_owned()])),
                },
                None => top.push((line.to_owned(), Vec::new())),
            }
        }
        let mut chosen: Option<String> = None;
        let item = |ui: &mut egui::Ui, text: &str, path: String, chosen: &mut Option<String>| {
            if text == "-" {
                ui.separator();
                return;
            }
            let (checked, label) = match text.strip_prefix("[x]") {
                Some(rest) => (true, rest.trim()),
                None => (false, text),
            };
            if ui.add(egui::Button::new(label).selected(checked).frame_when_inactive(false).min_size(egui::vec2(140.0, 0.0))).clicked() {
                *chosen = Some(path);
            }
        };
        // fenêtre de type Menu : les sous-menus s'ouvrent au survol, comme dans les menus egui
        let id = egui::Id::unique(("uidecraft-popup", menu.as_str()));
        let shown = egui::Popup::new(id, ctx.clone(), egui::PopupAnchor::Position(pos), egui::LayerId::new(egui::Order::Foreground, id))
            .kind(egui::PopupKind::Menu)
            .open(true)
            .show(|ui| {
                ui.set_min_width(150.0);
                for (t, kids) in &top {
                    if kids.is_empty() {
                        item(ui, t, t.trim_start_matches("[x]").trim().to_owned(), &mut chosen);
                    } else {
                        ui.menu_button(t, |ui| {
                            for k in kids {
                                item(ui, k, format!("{t}/{}", k.trim_start_matches("[x]").trim()), &mut chosen);
                            }
                        });
                    }
                }
            });
        // clic en dehors du menu et de ses sous-menus (couches au premier plan) : fermeture
        let pointer = ctx.input(|i| i.pointer.interact_pos()).unwrap_or_default();
        let over_menu = shown.as_ref().is_some_and(|r| r.response.rect.contains(pointer))
            || ctx.layer_id_at(pointer).is_some_and(|l| l.order == egui::Order::Foreground);
        let pressed_outside = ctx.input(|i| i.pointer.any_pressed()) && !over_menu;
        if chosen.is_some() || ctx.input(|i| i.key_pressed(egui::Key::Escape)) || pressed_outside {
            self.popup = None;
        }
        chosen.map(|arg| Event { component: menu, event: "OnItemClick".into(), arg })
    }

    fn message_ui(&mut self, ctx: &egui::Context) {
        let Some(m) = self.message.clone() else { return };
        let mut chosen: Option<String> = None;
        let resp = egui::Modal::new(egui::Id::unique(("uidecraft-message", m.sender.as_str()))).show(ctx, |ui| {
            ui.set_min_width(320.0);
            ui.set_max_width(520.0);
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                let (col, glyph) = match m.kind.as_str() {
                    "Avertissement" => (egui::Color32::from_rgb(245, 158, 11), "!"),
                    "Erreur" => (egui::Color32::from_rgb(220, 60, 60), "x"),
                    "Question" => (egui::Color32::from_rgb(139, 92, 246), "?"),
                    _ => (egui::Color32::from_rgb(59, 130, 246), "i"),
                };
                ui.painter().circle_filled(r.center(), 16.0, col);
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, glyph, egui::FontId::proportional(20.0), egui::Color32::WHITE);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(&m.title).strong().size(15.0));
                    ui.add_space(4.0);
                    ui.label(&m.text);
                });
            });
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for b in m.buttons.iter().rev() {
                    if ui.add(egui::Button::new(b).min_size(egui::vec2(80.0, 26.0))).clicked() {
                        chosen = Some(b.clone());
                    }
                }
            });
        });
        // Échap / clic hors de la boîte = dernier bouton (Annuler, Non...)
        if chosen.is_none() && resp.should_close() {
            chosen = m.buttons.last().cloned();
        }
        if let Some(b) = chosen {
            self.message = None;
            if !m.sender.is_empty() {
                self.emit_later(&m.sender, "OnClose", b);
            }
        }
    }

    // ------------------------------------------------------------ accès aux propriétés

    pub fn get(&self, name: &str, prop: &str) -> Option<&Value> {
        self.form.component(name).and_then(|c| c.prop(prop))
    }

    pub fn set(&mut self, name: &str, prop: &str, value: Value) {
        if let Some(c) = self.form.component_mut(name) {
            c.set(prop, value);
        }
    }

    /// Texte principal : `Text` (Edit, Memo) ou `Caption`.
    pub fn text(&self, name: &str) -> String {
        let Some(c) = self.form.component(name) else {
            return String::new();
        };
        if c.props.contains_key("Text") { c.text("Text") } else { c.text("Caption") }
    }

    pub fn set_text(&mut self, name: &str, text: impl Into<String>) {
        if let Some(c) = self.form.component_mut(name) {
            let key = if c.props.contains_key("Text") { "Text" } else { "Caption" };
            c.set(key, Value::Text(text.into()));
        }
    }

    pub fn checked(&self, name: &str) -> bool {
        self.form.component(name).is_some_and(|c| c.bool("Checked", false))
    }

    pub fn set_checked(&mut self, name: &str, b: bool) {
        self.set(name, "Checked", Value::Bool(b));
    }

    /// Valeur numérique : `Value` (SpinEdit), `Position` (TrackBar, ProgressBar) ou `ItemIndex`.
    pub fn value(&self, name: &str) -> f64 {
        let Some(c) = self.form.component(name) else {
            return 0.0;
        };
        for k in ["Value", "Position", "ItemIndex"] {
            if let Some(v) = c.prop(k).and_then(Value::as_f64) {
                return v;
            }
        }
        0.0
    }

    pub fn set_value(&mut self, name: &str, v: f64) {
        if let Some(c) = self.form.component_mut(name) {
            for k in ["Value", "Position"] {
                if c.props.contains_key(k) {
                    c.set(k, Value::Float(v));
                    return;
                }
            }
            if c.props.contains_key("ItemIndex") {
                c.set("ItemIndex", Value::Int(v as i64));
            }
        }
    }

    pub fn set_visible(&mut self, name: &str, b: bool) {
        self.set(name, "Visible", Value::Bool(b));
    }

    pub fn set_enabled(&mut self, name: &str, b: bool) {
        self.set(name, "Enabled", Value::Bool(b));
    }

    /// Ajoute une ligne à un Memo (`Text`) ou une GCodeConsole (`Lines`).
    pub fn append_line(&mut self, name: &str, line: &str) {
        if let Some(c) = self.form.component_mut(name) {
            let key = if c.props.contains_key("Lines") { "Lines" } else { "Text" };
            let mut s = c.text(key);
            if !s.is_empty() {
                s.push('\n');
            }
            s.push_str(line);
            c.set(key, Value::Text(s));
        }
    }

    /// Valeurs d'un DRO.
    pub fn set_dro(&mut self, name: &str, values: &[f64]) {
        let s: Vec<String> = values.iter().map(|v| format!("{v}")).collect();
        self.set(name, "Values", Value::Text(s.join(";")));
    }

    /// Octets d'un HexView.
    pub fn bytes(&self, name: &str) -> Vec<u8> {
        self.form.component(name).map(|c| crate::render::editors::parse_hex(&c.text("Data"))).unwrap_or_default()
    }

    /// Remplace les octets d'un HexView (dump d'une puce, fichier binaire...).
    pub fn set_bytes(&mut self, name: &str, data: &[u8]) {
        self.set(name, "Data", Value::Text(crate::render::editors::to_hex(data)));
    }

    /// Surligne la ligne `line` (à partir de 1, 0 = aucune) d'un CodeEditor : ligne de G-code en cours d'envoi.
    pub fn set_current_line(&mut self, name: &str, line: usize) {
        self.set(name, "HighlightLine", Value::Int(line as i64));
    }
}
