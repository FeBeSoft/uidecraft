//! Palette de composants et arborescence (structure) de la fiche.

use crate::app::{IdeApp, Sel};
use eframe::egui::{self, RichText, Ui};
use uidecraft_runtime::icons::icon_label;
use uidecraft_runtime::model::{Component, Form, Path as CPath};
use uidecraft_runtime::registry::ComponentDef;

/// En-tête d'onglet de la palette accordéon : barre pleine largeur, chevron, nombre de composants.
fn accordion_header(ui: &mut Ui, title: &str, count: usize, open: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::click());
    let v = ui.visuals();
    let fill = if open {
        v.selection.bg_fill.gamma_multiply(0.55)
    } else if resp.hovered() {
        v.widgets.hovered.weak_bg_fill
    } else {
        v.widgets.inactive.weak_bg_fill
    };
    ui.painter().rect_filled(rect, 4, fill);
    let col = if open { egui::Color32::WHITE } else { v.text_color() };
    let c = rect.left_center() + egui::vec2(12.0, 0.0);
    let pts = if open {
        vec![c + egui::vec2(-4.0, -2.0), c + egui::vec2(4.0, -2.0), c + egui::vec2(0.0, 3.0)]
    } else {
        vec![c + egui::vec2(-2.0, -4.0), c + egui::vec2(3.0, 0.0), c + egui::vec2(-2.0, 4.0)]
    };
    ui.painter().add(egui::Shape::convex_polygon(pts, col, egui::Stroke::NONE));
    ui.painter().text(rect.left_center() + egui::vec2(24.0, 0.0), egui::Align2::LEFT_CENTER, title, egui::FontId::proportional(13.5), col);
    ui.painter().text(
        rect.right_center() - egui::vec2(8.0, 0.0),
        egui::Align2::RIGHT_CENTER,
        count.to_string(),
        egui::FontId::proportional(11.0),
        col.gamma_multiply(0.7),
    );
    resp.on_hover_text(if open { "Replier" } else { "Ouvrir cet onglet (referme les autres)" })
}

/// Composants d'un onglet de palette.
fn palette_items(ui: &mut Ui, defs: &[&ComponentDef], tool: &mut Option<String>, add_now: &mut Option<String>) {
    for d in defs {
        let on = tool.as_deref() == Some(d.kind.as_str());
        let mut txt = RichText::new(&d.kind);
        if d.custom {
            txt = txt.italics();
        }
        let resp = icon_label(ui, on, &d.kind, txt).on_hover_text(format!(
            "{}\nClic : choisir, puis clic sur la fiche.\nDouble-clic : ajouter dans le conteneur sélectionné.",
            d.description
        ));
        if resp.double_clicked() {
            *add_now = Some(d.kind.clone());
        } else if resp.clicked() {
            *tool = if on { None } else { Some(d.kind.clone()) };
        }
    }
}

/// Liste aplatie (chemin, nom, type) de tous les composants.
pub fn flatten(form: &Form) -> Vec<(CPath, String, String)> {
    fn rec(list: &[Component], path: &mut CPath, out: &mut Vec<(CPath, String, String)>) {
        for (i, c) in list.iter().enumerate() {
            path.push(i);
            out.push((path.clone(), c.name.clone(), c.kind.clone()));
            rec(&c.children, path, out);
            path.pop();
        }
    }
    let mut out = Vec::new();
    rec(&form.children, &mut Vec::new(), &mut out);
    out
}

fn tree(ui: &mut Ui, list: &[Component], path: &mut CPath, sel: &Sel, clicked: &mut Option<CPath>) {
    for (i, c) in list.iter().enumerate() {
        path.push(i);
        let is_sel = matches!(sel, Sel::Comp(p) if p == path);
        let text = RichText::new(&c.name);
        let text = if c.bool("Visible", true) { text } else { text.weak() };
        if c.children.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(18.0);
                if icon_label(ui, is_sel, &c.kind, text).on_hover_text(&c.kind).clicked() {
                    *clicked = Some(path.clone());
                }
            });
        } else {
            let id = ui.make_persistent_id(("arbre", c.name.as_str()));
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true)
                .show_header(ui, |ui| {
                    if icon_label(ui, is_sel, &c.kind, text).on_hover_text(&c.kind).clicked() {
                        *clicked = Some(path.clone());
                    }
                })
                .body(|ui| tree(ui, &c.children, path, sel, clicked));
        }
        path.pop();
    }
}

impl IdeApp {
    pub fn palette_ui(&mut self, ui: &mut Ui) {
        let mut add_now: Option<String> = None;
        // filtre rapide (comme la recherche de la palette Delphi)
        let fid = ui.scope_id().with("filtre-palette");
        let mut filter: String = ui.data_mut(|d| d.get_temp(fid)).unwrap_or_default();
        ui.horizontal(|ui| {
            let w = ui.available_width();
            ui.add(egui::TextEdit::singleline(&mut filter).hint_text("Rechercher un composant").desired_width(w - 26.0));
            if ui.small_button("x").on_hover_text("Effacer la recherche").clicked() {
                filter.clear();
            }
        });
        ui.data_mut(|d| d.insert_temp(fid, filter.clone()));
        let needle = filter.trim().to_lowercase();
        let searching = !needle.is_empty();
        let accordion = self.settings.palette_accordion && !searching;

        egui::ScrollArea::vertical().id_salt("palette").auto_shrink(false).show(ui, |ui| {
            if icon_label(ui, self.tool.is_none(), "parent", "Sélection").clicked() {
                self.tool = None;
            }
            let cats = self.registry.categories();
            // outil choisi ailleurs (ruban) : ouvrir son onglet
            let tid = ui.scope_id().with("outil-precedent");
            let prev: Option<String> = ui.data_mut(|d| d.get_temp(tid)).flatten();
            if accordion
                && self.tool != prev
                && let Some(cat) = self.tool.as_deref().and_then(|k| self.registry.get(k)).map(|d| d.category.clone())
            {
                self.settings.palette_open = cat;
            }
            ui.data_mut(|d| d.insert_temp(tid, Some(self.tool.clone())));
            if accordion && !self.settings.palette_open.is_empty() && !cats.contains(&self.settings.palette_open) {
                // onglet ouvert disparu (plugin retiré...) : on ouvre celui de l'outil courant ou le premier
                self.settings.palette_open = self
                    .tool
                    .as_deref()
                    .and_then(|k| self.registry.get(k))
                    .map(|d| d.category.clone())
                    .or_else(|| cats.first().cloned())
                    .unwrap_or_default();
            }
            for cat in &cats {
                let defs: Vec<&ComponentDef> = self
                    .registry
                    .defs()
                    .iter()
                    .filter(|d| &d.category == cat)
                    .filter(|d| !searching || d.kind.to_lowercase().contains(&needle) || d.description.to_lowercase().contains(&needle))
                    .collect();
                if defs.is_empty() {
                    continue;
                }
                let open = !accordion || self.settings.palette_open == *cat;
                if accordion {
                    if accordion_header(ui, cat, defs.len(), open).clicked() {
                        self.settings.palette_open = if open { String::new() } else { cat.clone() };
                    }
                    if !open {
                        continue;
                    }
                    ui.indent(("accordeon", cat.as_str()), |ui| palette_items(ui, &defs, &mut self.tool, &mut add_now));
                } else {
                    egui::CollapsingHeader::new(RichText::new(cat).strong())
                        .id_salt(("palette-cat", cat.as_str()))
                        .default_open(true)
                        .open(searching.then_some(true))
                        .show(ui, |ui| palette_items(ui, &defs, &mut self.tool, &mut add_now));
                }
            }
            if searching
                && !self.registry.defs().iter().any(|d| d.kind.to_lowercase().contains(&needle) || d.description.to_lowercase().contains(&needle))
            {
                ui.weak("Aucun composant ne correspond.");
            }
        });
        if let Some(kind) = add_now {
            self.tool = None;
            let parent = self.target_container();
            let n = self.form.children_mut(&parent).map_or(0, |l| l.len()) as f32;
            let off = 16.0 + (n % 10.0) * self.settings.grid;
            self.add_component(&kind, parent, off, off);
        }
    }

    pub fn structure_ui(&mut self, ui: &mut Ui) {
        let mut clicked: Option<CPath> = None;
        let mut form_clicked = false;
        egui::ScrollArea::vertical().id_salt("structure").auto_shrink(false).show(ui, |ui| {
            if icon_label(ui, self.sel == Sel::Form, "window", RichText::new(&self.form.name).strong()).clicked() {
                form_clicked = true;
            }
            tree(ui, &self.form.children, &mut Vec::new(), &self.sel, &mut clicked);
        });
        if form_clicked {
            self.sel = Sel::Form;
        }
        if let Some(p) = clicked {
            self.select(p);
        }
    }
}
