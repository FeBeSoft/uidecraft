//! Inspecteur d'objets : propriétés et événements, comme dans Delphi.

use crate::app::{IdeApp, InspectorTab, Sel};
use crate::palette::flatten;
use crate::theme;
use eframe::egui::{self, RichText, Ui};
use uidecraft_runtime::model::{Align, FormTheme, Value, default_handler_name, is_identifier, snake_case};
use uidecraft_runtime::registry::PropKind;

/// Éditeur d'une valeur ; renvoie vrai si modifiée.
fn edit_value(ui: &mut Ui, kind: &PropKind, v: &mut Value, id: &str, w: f32) -> bool {
    match kind {
        PropKind::Bool => {
            let mut b = v.as_bool().unwrap_or(false);
            let lbl = if b { "Vrai" } else { "Faux" };
            let ch = ui.checkbox(&mut b, lbl).changed();
            if ch {
                *v = Value::Bool(b);
            }
            ch
        }
        PropKind::Int => {
            let mut i = v.as_i64().unwrap_or(0);
            let ch = ui.add(egui::DragValue::new(&mut i)).changed();
            if ch {
                *v = Value::Int(i);
            }
            ch
        }
        PropKind::Float => {
            let mut f = v.as_f64().unwrap_or(0.0);
            let ch = ui.add(egui::DragValue::new(&mut f).speed(0.1).max_decimals(4)).changed();
            if ch {
                *v = Value::Float(f);
            }
            ch
        }
        PropKind::Text => {
            let mut s = v.as_str().map(str::to_owned).unwrap_or_else(|| v.display());
            let ch = ui.add(egui::TextEdit::singleline(&mut s).desired_width(w)).changed();
            if ch {
                *v = Value::Text(s);
            }
            ch
        }
        PropKind::MultiText => {
            let mut s = v.as_str().map(str::to_owned).unwrap_or_else(|| v.display());
            let ch = ui.add(egui::TextEdit::multiline(&mut s).desired_rows(3).desired_width(w)).changed();
            if ch {
                *v = Value::Text(s);
            }
            ch
        }
        PropKind::Color => {
            let mut c = v.as_color().unwrap_or([0, 0, 0, 0]);
            let ch = ui.color_edit_button_srgba_unmultiplied(&mut c).changed();
            ui.label(RichText::new(Value::Color(c).display()).monospace().small());
            if ch {
                *v = Value::Color(c);
            }
            ch
        }
        PropKind::Choice(items) => {
            let mut s = v.as_str().map(str::to_owned).unwrap_or_else(|| v.display());
            let before = s.clone();
            egui::ComboBox::from_id_salt(("choix", id)).selected_text(&s).show_ui(ui, |ui| {
                for it in items {
                    ui.selectable_value(&mut s, it.clone(), it);
                }
            });
            if s != before {
                *v = Value::Text(s);
                true
            } else {
                false
            }
        }
    }
}

impl IdeApp {
    pub fn inspector(&mut self, ui: &mut Ui) {
        // largeur fixe de la colonne des valeurs : un champ « infini » ferait grandir le panneau à chaque image
        self.insp_w = (ui.available_width() - 110.0).clamp(80.0, 400.0);
        // choix de l'objet
        let current = match self.selected() {
            Some(c) => format!("{} : {}", c.name, c.kind),
            None => format!("{} : Form", self.form.name),
        };
        let mut pick: Option<Option<Vec<usize>>> = None;
        egui::ComboBox::from_id_salt("objet").selected_text(current).width(self.insp_w + 100.0).show_ui(ui, |ui| {
            if ui.selectable_label(self.sel == Sel::Form, format!("▣ {} : Form", self.form.name)).clicked() {
                pick = Some(None);
            }
            for (p, name, kind) in flatten(&self.form) {
                let on = matches!(&self.sel, Sel::Comp(s) if *s == p);
                let indent = "   ".repeat(p.len().saturating_sub(1));
                if ui.selectable_label(on, format!("{indent}{name} : {kind}")).clicked() {
                    pick = Some(Some(p));
                }
            }
        });
        match pick {
            Some(None) => self.sel = Sel::Form,
            Some(Some(p)) => self.select(p),
            None => {}
        }
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.inspector_tab, InspectorTab::Props, "Propriétés");
            ui.selectable_value(&mut self.inspector_tab, InspectorTab::Events, "Événements");
        });
        ui.separator();
        egui::ScrollArea::vertical().id_salt("inspecteur").auto_shrink(false).show(ui, |ui| match (self.inspector_tab, self.sel.clone()) {
            (InspectorTab::Props, Sel::Form) => self.form_props(ui),
            (InspectorTab::Props, Sel::Comp(p)) => self.comp_props(ui, &p),
            (InspectorTab::Events, Sel::Form) => self.form_events(ui),
            (InspectorTab::Events, Sel::Comp(p)) => self.comp_events(ui, &p),
        });
    }

    /// Champ « Name » : appliqué à la validation, refusé s'il est invalide ou déjà pris.
    fn name_field(&mut self, ui: &mut Ui, current: &str) -> Option<String> {
        let mut buf = match &self.name_buf {
            Some((orig, b)) if orig == current => b.clone(),
            _ => current.to_owned(),
        };
        let resp = ui.add(egui::TextEdit::singleline(&mut buf).desired_width(self.insp_w));
        if resp.changed() {
            self.name_buf = Some((current.to_owned(), buf.clone()));
        }
        if resp.lost_focus() {
            self.name_buf = None;
            if buf != current {
                if !is_identifier(&buf) {
                    self.msg(format!("⚠ « {buf} » n'est pas un nom valide (lettres, chiffres, _ ; pas de chiffre au début)."));
                } else if self.form.all().iter().any(|c| c.name == buf) || buf == self.form.name {
                    self.msg(format!("⚠ Le nom « {buf} » est déjà utilisé."));
                } else {
                    return Some(buf);
                }
            }
        }
        None
    }

    fn form_props(&mut self, ui: &mut Ui) {
        egui::Grid::new("props-fiche").num_columns(2).striped(true).spacing([8.0, 4.0]).show(ui, |ui| {
            ui.label("Name");
            let cur = self.form.name.clone();
            if let Some(n) = self.name_field(ui, &cur) {
                self.form.name = n;
            }
            ui.end_row();
            ui.label("Caption");
            ui.add(egui::TextEdit::singleline(&mut self.form.caption).desired_width(self.insp_w));
            ui.end_row();
            ui.label("Width");
            ui.add(egui::DragValue::new(&mut self.form.width).range(120.0..=4000.0));
            ui.end_row();
            ui.label("Height");
            ui.add(egui::DragValue::new(&mut self.form.height).range(80.0..=4000.0));
            ui.end_row();
            ui.label("Theme");
            egui::ComboBox::from_id_salt("theme-fiche").selected_text(format!("{:?}", self.form.theme)).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.form.theme, FormTheme::Sombre, "Sombre");
                ui.selectable_value(&mut self.form.theme, FormTheme::Clair, "Clair");
            });
            ui.end_row();
        });
        ui.add_space(8.0);
        ui.label(RichText::new(format!("Module Rust : {}.rs", snake_case(&self.form.name))).weak().small());
        ui.label(RichText::new(format!("Dépendance runtime : {}", self.settings.effective_runtime_dep())).weak().small());
    }

    fn comp_props(&mut self, ui: &mut Ui, path: &[usize]) {
        let Some(orig) = self.form.get(path).cloned() else { return };
        let mut c = orig.clone();
        let def = self.registry.get(&c.kind).cloned();
        // PopupMenu : liste des menus contextuels de la fiche, comme l'inspecteur Delphi
        let mut popups: Vec<String> = vec![String::new()];
        popups.extend(self.form.all().iter().filter(|x| x.kind == "PopupMenu").map(|x| x.name.clone()));
        let aligned = c.align != Align::None;
        let w = self.insp_w;
        let mut rename = None;
        egui::Grid::new(("props", c.name.as_str())).num_columns(2).striped(true).spacing([8.0, 4.0]).show(ui, |ui| {
            ui.label("Name");
            rename = self.name_field(ui, &orig.name);
            ui.end_row();
            ui.label("Type");
            ui.label(RichText::new(&c.kind).color(theme::LILAS));
            ui.end_row();
            ui.label("Align").on_hover_text("Comme la VCL : Top, Bottom, Left, Right puis Client se partagent la zone du parent");
            egui::ComboBox::from_id_salt("align").selected_text(c.align.label()).show_ui(ui, |ui| {
                for a in Align::ALL {
                    ui.selectable_value(&mut c.align, a, a.label());
                }
            });
            ui.end_row();
            for (label, val, enabled) in [
                ("Left", &mut c.left, !aligned),
                ("Top", &mut c.top, !aligned),
                ("Width", &mut c.width, !matches!(c.align, Align::Top | Align::Bottom | Align::Client)),
                ("Height", &mut c.height, !matches!(c.align, Align::Left | Align::Right | Align::Client)),
            ] {
                ui.label(label);
                ui.add_enabled(enabled, egui::DragValue::new(val));
                ui.end_row();
            }
            if let Some(def) = &def {
                for pd in &def.props {
                    ui.label(&pd.name).on_hover_text(&pd.hint);
                    let mut v = c.props.get(&pd.name).cloned().unwrap_or_else(|| pd.default.clone());
                    let kind = if pd.name == "PopupMenu" { PropKind::Choice(popups.clone()) } else { pd.kind.clone() };
                    if edit_value(ui, &kind, &mut v, &format!("{}.{}", c.name, pd.name), w) {
                        c.props.insert(pd.name.clone(), v);
                    }
                    ui.end_row();
                }
            }
            // propriétés orphelines (plugin retiré, ancienne version...)
            let known: Vec<String> = def.as_ref().map(|d| d.props.iter().map(|p| p.name.clone()).collect()).unwrap_or_default();
            let orphans: Vec<String> = c.props.keys().filter(|k| !known.contains(k)).cloned().collect();
            for k in orphans {
                ui.label(RichText::new(&k).italics());
                ui.horizontal(|ui| {
                    let mut v = c.props.get(&k).cloned().unwrap_or(Value::Text(String::new()));
                    if edit_value(ui, &PropKind::Text, &mut v, &k, w - 30.0) {
                        c.props.insert(k.clone(), v);
                    }
                    if ui.small_button("✕").on_hover_text("Retirer cette propriété").clicked() {
                        c.props.remove(&k);
                    }
                });
                ui.end_row();
            }
        });
        if let Some(n) = rename {
            c.name = n;
        }
        if c != orig
            && let Some(slot) = self.form.get_mut(path)
        {
            *slot = c;
        }
        if let Some(def) = def {
            ui.add_space(6.0);
            ui.label(RichText::new(def.description).weak().small());
        }
    }

    fn handler_row(ui: &mut Ui, ev: &str, arg: &str, current: Option<&String>, default: &str, w: f32) -> Option<Option<String>> {
        let mut out = None;
        let lbl = ui.label(ev);
        if !arg.is_empty() {
            lbl.on_hover_text(format!("arg : {arg}"));
        }
        ui.horizontal(|ui| {
            let mut s = current.cloned().unwrap_or_default();
            let resp = ui.add(egui::TextEdit::singleline(&mut s).desired_width(w - 56.0).hint_text("(aucun)"));
            if resp.changed() {
                out = Some(if s.trim().is_empty() { None } else { Some(s.trim().to_owned()) });
            }
            if resp.double_clicked() || ui.small_button("⚡").on_hover_text(format!("Créer {default}()")).clicked() {
                out = Some(Some(current.cloned().unwrap_or_else(|| default.to_owned())));
            }
            if current.is_some() && ui.small_button("✕").on_hover_text("Délier").clicked() {
                out = Some(None);
            }
        });
        out
    }

    fn form_events(&mut self, ui: &mut Ui) {
        let name = self.form.name.clone();
        egui::Grid::new("evt-fiche").num_columns(2).striped(true).show(ui, |ui| {
            let ev = "OnCreate";
            if let Some(ch) =
                Self::handler_row(ui, ev, "appelé une fois au démarrage", self.form.events.get(ev), &default_handler_name(&name, ev), self.insp_w)
            {
                match ch {
                    Some(h) if is_identifier(&h) => {
                        self.form.events.insert(ev.into(), h);
                    }
                    Some(_) => {}
                    None => {
                        self.form.events.remove(ev);
                    }
                }
            }
            ui.end_row();
        });
        self.events_footer(ui);
    }

    fn comp_events(&mut self, ui: &mut Ui, path: &[usize]) {
        let Some(c) = self.form.get(path).cloned() else { return };
        let defs = self.registry.get(&c.kind).map(|d| d.events.clone()).unwrap_or_default();
        if defs.is_empty() {
            ui.label(RichText::new(format!("{} n'émet pas d'événement.", c.kind)).weak());
        }
        let mut changes = Vec::new();
        let w = self.insp_w;
        egui::Grid::new(("evt", c.name.as_str())).num_columns(2).striped(true).show(ui, |ui| {
            for e in &defs {
                if let Some(ch) = Self::handler_row(ui, &e.name, &e.arg, c.events.get(&e.name), &default_handler_name(&c.name, &e.name), w) {
                    changes.push((e.name.clone(), ch));
                }
                ui.end_row();
            }
        });
        if !changes.is_empty()
            && let Some(cm) = self.form.get_mut(path)
        {
            for (ev, ch) in changes {
                match ch {
                    Some(h) if is_identifier(&h) => {
                        cm.events.insert(ev, h);
                    }
                    Some(_) => {}
                    None => {
                        cm.events.remove(&ev);
                    }
                }
            }
        }
        self.events_footer(ui);
    }

    fn events_footer(&self, ui: &mut Ui) {
        ui.add_space(8.0);
        ui.label(
            RichText::new(format!(
                "⚡ ou double-clic : nom par défaut. Les fonctions sont ajoutées à src/{}.rs à la génération (Ctrl+G), sans jamais toucher à ton code.",
                snake_case(&self.form.name)
            ))
            .weak()
            .small(),
        );
    }
}
