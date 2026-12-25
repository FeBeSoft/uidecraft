//! Éléments d'interface communs aux fenêtres Options et Projet (modèle GraveoCraft).

use crate::theme;
use eframe::egui::{self, Color32, RichText, Sense, Ui, vec2};

/// Interrupteur marche / arrêt.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> egui::Response {
    let size = vec2(38.0, 20.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let bg = if *on { theme::VIOLET } else { ui.visuals().widgets.inactive.bg_fill };
    ui.painter().rect_filled(rect, rect.height() / 2.0, bg);
    let x = egui::lerp((rect.left() + 10.0)..=(rect.right() - 10.0), t);
    ui.painter().circle_filled(egui::pos2(x, rect.center().y), 7.5, Color32::WHITE);
    resp
}

/// Une ligne d'options : libellé en gras + explication à gauche, commande à droite.
pub fn orow(ui: &mut Ui, title: &str, desc: &str, ctl: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    ui.horizontal(|ui| {
        ui.set_min_height(42.0);
        ui.allocate_ui_with_layout(vec2((w - 290.0).max(160.0), 40.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.add_space(4.0);
            ui.label(RichText::new(title).strong());
            if !desc.is_empty() {
                ui.add(egui::Label::new(RichText::new(desc).small().weak()).wrap());
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), ctl);
    });
    ui.separator();
}

/// Ligne de type « dossier » : chemin en petit, bouton Ouvrir.
pub fn path_row(ui: &mut Ui, title: &str, desc: &str, path: &std::path::Path) -> bool {
    let mut open = false;
    orow(ui, title, &format!("{desc}{}{}", if desc.is_empty() { "" } else { "\n" }, path.display()), |ui| {
        open = ui.button("Ouvrir le dossier").clicked();
    });
    open
}

#[derive(Clone, Copy)]
pub struct PageDef {
    pub key: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub desc: &'static str,
    pub tabs: &'static [&'static str],
}

/// Cadre commun : navigation à gauche, titre, description et onglets à droite.
/// Appelle `body(ui, page, onglet)` pour le contenu. La page « À propos » gère elle-même son
/// défilement et porte un bouton « Fermer » en pied ; renvoie vrai s'il a été cliqué.
pub fn paged(ui: &mut Ui, pages: &[PageDef], cur: &mut &'static str, tab: &mut usize, body: impl FnOnce(&mut Ui, &'static str, &'static str)) -> bool {
    let page = pages.iter().find(|p| p.key == *cur).copied().unwrap_or(pages[0]);
    let h = ui.available_height();
    let mut fermer = false;
    ui.horizontal_top(|ui| {
        // navigation
        ui.allocate_ui_with_layout(vec2(200.0, h), egui::Layout::top_down_justified(egui::Align::Min), |ui| {
            let mut g = "";
            for p in pages {
                if p.group != g {
                    g = p.group;
                    ui.add_space(8.0);
                    ui.label(RichText::new(g.to_uppercase()).small().strong().color(ui.visuals().weak_text_color()));
                }
                if ui.selectable_label(p.key == page.key, format!("{}  {}", p.icon, p.name)).clicked() && *cur != p.key {
                    *cur = p.key;
                    *tab = 0;
                }
            }
        });
        ui.separator();
        // page
        ui.vertical(|ui| {
            ui.heading(RichText::new(page.name).color(theme::VIOLET_VIF));
            if !page.desc.is_empty() {
                ui.label(RichText::new(page.desc).weak());
            }
            let t = (*tab).min(page.tabs.len().saturating_sub(1));
            if page.tabs.len() > 1 {
                ui.add_space(4.0);
                tab_bar(ui, page.tabs, t, tab);
            }
            ui.separator();
            let name = page.tabs.get(t).copied().unwrap_or("");
            if page.key == "about" {
                let size = vec2(ui.available_width(), (ui.available_height() - 40.0).max(120.0));
                ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_min_size(size);
                    body(ui, page.key, name);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    fermer = ui.add(egui::Button::new("Fermer").min_size(vec2(100.0, 28.0))).clicked();
                });
            } else {
                egui::ScrollArea::vertical().id_salt(("page", page.key, t)).auto_shrink(false).show(ui, |ui| body(ui, page.key, name));
            }
        });
    });
    fermer
}

/// Barre d'onglets : marges puis taille du texte réduites au besoin, elle ne dépasse jamais.
fn tab_bar(ui: &mut Ui, tabs: &[&str], current: usize, tab: &mut usize) {
    let mut font = egui::TextStyle::Button.resolve(ui.style());
    let n = tabs.len() as f32;
    let text: f32 = tabs.iter().map(|t| ui.painter().layout_no_wrap((*t).to_owned(), font.clone(), Color32::WHITE).size().x).sum();
    let gap = 4.0;
    // place laissée au texte, avec au moins 3 px de marge de chaque côté des onglets
    let room = ui.available_width() - n * (gap + 6.0);
    if text > room {
        font.size *= (room / text).max(0.6);
    }
    let pad = (((ui.available_width() - text.min(room)) / n - gap) / 2.0).clamp(3.0, 8.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.spacing_mut().button_padding.x = pad;
        for (i, name) in tabs.iter().enumerate() {
            if ui.selectable_label(i == current, RichText::new(*name).font(font.clone())).clicked() {
                *tab = i;
            }
        }
    });
}
