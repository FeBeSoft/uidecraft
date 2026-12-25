//! Concepteur de fiche : rendu WYSIWYG, sélection, déplacement, redimensionnement, dépôt.

use crate::app::{IdeApp, InspectorTab, Sel};
use crate::theme;
use eframe::egui::{self, Color32, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use uidecraft_runtime::model::{Align, FormTheme, Path as CPath, default_handler_name};
use uidecraft_runtime::render::{Renderer, render_list, tab_rects};

const TITLE_H: f32 = 28.0;
const MARGIN: f32 = 28.0;
const HANDLE: f32 = 7.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Handle {
    pub dx: i8,
    pub dy: i8,
}

#[derive(Clone, Debug)]
pub enum Drag {
    None,
    Move { path: CPath, start: Pos2, orig: (f32, f32) },
    Resize { path: CPath, handle: Handle, start: Pos2, orig: (f32, f32, f32, f32) },
    FormResize { start: Pos2, orig: (f32, f32) },
}

pub fn form_visuals(t: FormTheme) -> egui::Visuals {
    match t {
        FormTheme::Sombre => egui::Visuals::dark(),
        FormTheme::Clair => egui::Visuals::light(),
    }
}

/// Poignées disponibles selon l'alignement.
fn handles(rect: Rect, align: Align) -> Vec<(Handle, Rect)> {
    let all: &[(i8, i8)] = match align {
        Align::None => &[(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)],
        Align::Top => &[(0, 1)],
        Align::Bottom => &[(0, -1)],
        Align::Left => &[(1, 0)],
        Align::Right => &[(-1, 0)],
        Align::Client => &[],
    };
    all.iter()
        .map(|&(dx, dy)| {
            let x = match dx {
                -1 => rect.min.x,
                0 => rect.center().x,
                _ => rect.max.x,
            };
            let y = match dy {
                -1 => rect.min.y,
                0 => rect.center().y,
                _ => rect.max.y,
            };
            (Handle { dx, dy }, Rect::from_center_size(pos2(x, y), Vec2::splat(HANDLE)))
        })
        .collect()
}

fn cursor_for(h: Handle) -> CursorIcon {
    match (h.dx, h.dy) {
        (-1, -1) | (1, 1) => CursorIcon::ResizeNwSe,
        (1, -1) | (-1, 1) => CursorIcon::ResizeNeSw,
        (0, _) => CursorIcon::ResizeVertical,
        _ => CursorIcon::ResizeHorizontal,
    }
}

impl IdeApp {
    fn snapv(&self, v: f32) -> f32 {
        if self.settings.snap && self.settings.grid > 0.0 { (v / self.settings.grid).round() * self.settings.grid } else { v.round() }
    }

    /// Composant le plus haut sous le pointeur.
    fn hit(&self, p: Pos2) -> Option<usize> {
        self.placed.iter().rposition(|pl| pl.rect.contains(p))
    }

    /// Conteneur (chemin, zone cliente) le plus profond sous le pointeur.
    fn container_at(&self, p: Pos2, form_client: Rect) -> (CPath, Rect) {
        self.placed.iter().rev().find_map(|pl| pl.client.filter(|c| c.contains(p)).map(|c| (pl.path.clone(), c))).unwrap_or((Vec::new(), form_client))
    }

    fn selected_rect(&self) -> Option<(CPath, Rect, Align)> {
        let Sel::Comp(p) = &self.sel else { return None };
        self.placed.iter().find(|pl| &pl.path == p).map(|pl| (p.clone(), pl.rect, pl.align))
    }

    /// Crée (ou retrouve) le gestionnaire de l'événement principal du composant sélectionné.
    pub fn create_main_event(&mut self) {
        let Sel::Comp(p) = self.sel.clone() else {
            let h = default_handler_name(&self.form.name, "OnCreate");
            self.form.events.entry("OnCreate".into()).or_insert(h.clone());
            self.inspector_tab = InspectorTab::Events;
            self.msg(format!("Événement {}.OnCreate → {h}()", self.form.name));
            return;
        };
        let Some(c) = self.form.get(&p) else { return };
        let Some(ev) = self.registry.get(&c.kind).and_then(|d| d.events.first()).map(|e| e.name.clone()) else {
            self.msg(format!("{} n'a pas d'événement.", c.kind));
            return;
        };
        let name = c.name.clone();
        let h = default_handler_name(&name, &ev);
        if let Some(c) = self.form.get_mut(&p) {
            let h = c.events.entry(ev.clone()).or_insert(h).clone();
            self.inspector_tab = InspectorTab::Events;
            self.msg(format!("Événement {name}.{ev} → {h}() (créé à la prochaine génération)"));
        }
    }

    pub fn designer(&mut self, ui: &mut Ui) {
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            let need = vec2(self.form.width + 2.0 * MARGIN + 40.0, self.form.height + TITLE_H + 2.0 * MARGIN + 40.0);
            let size = need.max(ui.available_size());
            let (area, _) = ui.allocate_exact_size(size, Sense::hover());
            let win = Rect::from_min_size(area.min + vec2(MARGIN, MARGIN), vec2(self.form.width, self.form.height + TITLE_H));
            let client = Rect::from_min_size(pos2(win.min.x, win.min.y + TITLE_H), vec2(self.form.width, self.form.height));
            self.draw_window_frame(ui, win);

            // --- contenu de la fiche, avec le thème de l'application finale
            let visuals = form_visuals(self.form.theme);
            let mut cui = ui.new_child(UiBuilder::new().max_rect(client).id_salt("fiche-conception"));
            cui.set_clip_rect(client.intersect(ui.clip_rect()));
            cui.style_mut().visuals = visuals.clone();
            cui.painter().rect_filled(client, 0, visuals.panel_fill);
            if self.settings.show_grid && self.settings.grid >= 4.0 {
                let dot = if self.form.theme == FormTheme::Sombre { Color32::from_white_alpha(28) } else { Color32::from_black_alpha(40) };
                let mut y = client.min.y;
                while y <= client.max.y {
                    let mut x = client.min.x;
                    while x <= client.max.x {
                        cui.painter().rect_filled(Rect::from_min_size(pos2(x, y), Vec2::splat(1.0)), 0, dot);
                        x += self.settings.grid;
                    }
                    y += self.settings.grid;
                }
            }
            let mut children = self.form.children.clone();
            let mut r = Renderer::new(true);
            r.registry = Some(&self.registry);
            render_list(&mut cui, &mut children, client, &mut Vec::new(), &mut r);
            self.placed = r.placed;

            // --- couche d'interaction par-dessus la fiche
            let resp = ui.interact(client.expand(HANDLE), ui.make_persistent_id("conception"), Sense::click_and_drag());
            let form_handle = Rect::from_center_size(client.max, Vec2::splat(10.0));
            let fh = ui.interact(form_handle, ui.make_persistent_id("taille-fiche"), Sense::drag());
            self.interact(ui, &resp, &fh, client);
            self.draw_overlay(ui, client, &resp, form_handle);
        });
    }

    fn draw_window_frame(&self, ui: &Ui, win: Rect) {
        let p = ui.painter();
        p.rect_filled(win.translate(vec2(5.0, 6.0)), 8, Color32::from_black_alpha(90));
        let title = Rect::from_min_size(win.min, vec2(win.width(), TITLE_H));
        p.rect_filled(title, egui::CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 }, theme::VIOLET_FONCE);
        p.rect_filled(
            Rect::from_min_size(title.min, vec2(title.width() * 0.6, TITLE_H)),
            egui::CornerRadius { nw: 8, ne: 0, sw: 0, se: 0 },
            theme::VIOLET.gamma_multiply(0.7),
        );
        p.text(
            title.left_center() + vec2(12.0, 0.0),
            egui::Align2::LEFT_CENTER,
            &self.form.caption,
            egui::FontId::proportional(14.0),
            Color32::WHITE,
        );
        p.text(
            title.right_center() - vec2(12.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            "—   ☐   ✕",
            egui::FontId::proportional(13.0),
            Color32::from_white_alpha(200),
        );
        p.rect_stroke(win, egui::CornerRadius { nw: 8, ne: 8, sw: 2, se: 2 }, Stroke::new(1.0, theme::VIOLET), StrokeKind::Outside);
    }

    fn interact(&mut self, ui: &mut Ui, resp: &egui::Response, fh: &egui::Response, client: Rect) {
        let (pressed, sec_pressed, down, pos, origin, shift) = ui.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.secondary_pressed(),
                i.pointer.primary_down(),
                i.pointer.interact_pos(),
                i.pointer.press_origin(),
                i.modifiers.shift,
            )
        });
        let hover = ui.input(|i| i.pointer.hover_pos());
        self.pointer_form = hover.filter(|p| client.contains(*p)).map(|p| (p - client.min).to_pos2());

        // redimensionnement de la fiche (poignée en bas à droite)
        if fh.hovered() || matches!(self.drag, Drag::FormResize { .. }) {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeNwSe);
        }
        if fh.drag_started()
            && let Some(o) = origin
        {
            self.drag = Drag::FormResize { start: o, orig: (self.form.width, self.form.height) };
        }

        if pressed
            && resp.is_pointer_button_down_on()
            && !fh.hovered()
            && let Some(p) = origin.or(pos)
        {
            self.on_press(ui, p, client, shift);
        }
        if sec_pressed
            && resp.hovered()
            && let Some(p) = hover
        {
            match self.hit(p) {
                Some(i) => self.sel = Sel::Comp(self.placed[i].path.clone()),
                None => self.sel = Sel::Form,
            }
        }
        if resp.double_clicked() && self.settings.dblclick_event {
            self.create_main_event();
        }

        // glissement
        if let (Some(p), true) = (pos, resp.dragged() || fh.dragged()) {
            match self.drag.clone() {
                Drag::Move { path, start, orig } => {
                    let d = p - start;
                    let (l, t) = (self.snapv(orig.0 + d.x), self.snapv(orig.1 + d.y));
                    if let Some(c) = self.form.get_mut(&path) {
                        c.left = l;
                        c.top = t;
                    }
                    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                }
                Drag::Resize { path, handle, start, orig } => {
                    let d = p - start;
                    let (ol, ot, ow, oh) = orig;
                    let (mut l, mut t, mut w, mut h) = orig;
                    match handle.dx {
                        -1 => {
                            l = self.snapv(ol + d.x);
                            w = ol + ow - l;
                        }
                        1 => w = self.snapv(ol + ow + d.x) - ol,
                        _ => {}
                    }
                    match handle.dy {
                        -1 => {
                            t = self.snapv(ot + d.y);
                            h = ot + oh - t;
                        }
                        1 => h = self.snapv(ot + oh + d.y) - ot,
                        _ => {}
                    }
                    if let Some(c) = self.form.get_mut(&path) {
                        if c.align == Align::None {
                            if w >= 4.0 {
                                c.left = l;
                                c.width = w;
                            }
                            if h >= 4.0 {
                                c.top = t;
                                c.height = h;
                            }
                        } else {
                            c.width = w.max(4.0);
                            c.height = h.max(4.0);
                        }
                    }
                    ui.ctx().set_cursor_icon(cursor_for(handle));
                }
                Drag::FormResize { start, orig } => {
                    let d = p - start;
                    self.form.width = self.snapv(orig.0 + d.x).max(120.0);
                    self.form.height = self.snapv(orig.1 + d.y).max(80.0);
                }
                Drag::None => {}
            }
        }
        if !down {
            self.drag = Drag::None;
        }

        // curseurs au survol
        if matches!(self.drag, Drag::None) {
            if self.tool.is_some() && resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            } else if let (Some(p), Some((_, rect, align))) = (hover, self.selected_rect()) {
                if let Some((h, _)) = handles(rect, align).into_iter().find(|(_, r)| r.expand(2.0).contains(p)) {
                    ui.ctx().set_cursor_icon(cursor_for(h));
                } else if rect.contains(p) && align == Align::None {
                    ui.ctx().set_cursor_icon(CursorIcon::Move);
                }
            }
        }

        // menu contextuel
        resp.context_menu(|ui| {
            let has = matches!(self.sel, Sel::Comp(_));
            if let Some(c) = self.selected() {
                ui.label(egui::RichText::new(format!("{} : {}", c.name, c.kind)).strong());
                ui.separator();
            }
            if ui.add_enabled(has, egui::Button::new("Créer l'événement principal")).clicked() {
                self.create_main_event();
                ui.close();
            }
            ui.separator();
            if ui.add_enabled(has, egui::Button::new("Couper")).clicked() {
                self.cut_selected();
                ui.close();
            }
            if ui.add_enabled(has, egui::Button::new("Copier")).clicked() {
                self.copy_selected();
                ui.close();
            }
            if ui.add_enabled(self.clipboard.is_some(), egui::Button::new("Coller")).clicked() {
                self.paste();
                ui.close();
            }
            if ui.add_enabled(has, egui::Button::new("Dupliquer")).clicked() {
                self.duplicate();
                ui.close();
            }
            if ui.add_enabled(has, egui::Button::new("Supprimer")).clicked() {
                self.delete_selected();
                ui.close();
            }
            ui.separator();
            if ui.add_enabled(has, egui::Button::new("Premier plan")).clicked() {
                self.reorder(true);
                ui.close();
            }
            if ui.add_enabled(has, egui::Button::new("Arrière-plan")).clicked() {
                self.reorder(false);
                ui.close();
            }
            if ui.add_enabled(has, egui::Button::new("Sélectionner le parent")).clicked() {
                self.select_parent();
                ui.close();
            }
        });
    }

    fn on_press(&mut self, ui: &Ui, p: Pos2, client: Rect, shift: bool) {
        // 1. dépôt d'un composant
        if let Some(kind) = self.tool.clone() {
            let (path, cl) = self.container_at(p, client);
            let def_size = self.registry.get(&kind).map(|d| d.default_size).unwrap_or((80.0, 24.0));
            let x = self.snapv(p.x - cl.min.x);
            let y = self.snapv(p.y - cl.min.y);
            let _ = def_size;
            self.add_component(&kind, path, x, y);
            if shift == self.settings.keep_tool {
                self.tool = None;
            }
            return;
        }
        // 2. poignée de la sélection
        if let Some((path, rect, align)) = self.selected_rect()
            && let Some((h, _)) = handles(rect, align).into_iter().find(|(_, r)| r.expand(2.0).contains(p))
        {
            if let Some(c) = self.form.get(&path) {
                self.drag = Drag::Resize { path, handle: h, start: p, orig: (c.left, c.top, c.width, c.height) };
            }
            return;
        }
        // 3. sélection + déplacement
        match self.hit(p) {
            Some(i) => {
                let pl = self.placed[i].clone();
                // clic sur un onglet de PageControl : changer de page
                if let Some(c) = self.form.get(&pl.path)
                    && c.kind == "PageControl"
                    && let Some(ti) = tab_rects(ui, c, pl.rect).iter().position(|r| r.contains(p))
                    && let Some(c) = self.form.get_mut(&pl.path)
                {
                    c.set("ActivePage", uidecraft_runtime::model::Value::Int(ti as i64));
                }
                self.sel = Sel::Comp(pl.path.clone());
                if pl.align == Align::None
                    && let Some(c) = self.form.get(&pl.path)
                {
                    self.drag = Drag::Move { path: pl.path, start: p, orig: (c.left, c.top) };
                }
            }
            None => self.sel = Sel::Form,
        }
    }

    fn draw_overlay(&self, ui: &Ui, client: Rect, resp: &egui::Response, form_handle: Rect) {
        let p = ui.painter().with_clip_rect(client.expand(HANDLE + 2.0).intersect(ui.clip_rect()));
        let hover = ui.input(|i| i.pointer.hover_pos());

        // cible du dépôt
        if self.tool.is_some() {
            if let Some(h) = hover.filter(|_| resp.hovered()) {
                let (_, cl) = self.container_at(h, client);
                p.rect_stroke(cl, 0, Stroke::new(1.5, theme::ACCENT), StrokeKind::Inside);
                if let Some(kind) = &self.tool {
                    let s = self.registry.get(kind).map(|d| d.default_size).unwrap_or((80.0, 24.0));
                    let o = pos2(cl.min.x + self.snapv(h.x - cl.min.x), cl.min.y + self.snapv(h.y - cl.min.y));
                    p.rect_stroke(Rect::from_min_size(o, vec2(s.0, s.1)), 2, Stroke::new(1.0, theme::ACCENT.gamma_multiply(0.7)), StrokeKind::Inside);
                }
            }
        } else if let Some(h) = hover.filter(|_| resp.hovered() && matches!(self.drag, Drag::None)) {
            // survol
            if let Some(i) = self.hit(h)
                && Sel::Comp(self.placed[i].path.clone()) != self.sel
            {
                p.rect_stroke(self.placed[i].rect, 0, Stroke::new(1.0, theme::VIOLET_VIF.gamma_multiply(0.5)), StrokeKind::Outside);
            }
        }

        // sélection
        match self.selected_rect() {
            Some((_, rect, align)) => {
                p.rect_stroke(rect, 0, Stroke::new(1.5, theme::VIOLET_VIF), StrokeKind::Outside);
                for (_, hr) in handles(rect, align) {
                    p.rect_filled(hr, 1, Color32::WHITE);
                    p.rect_stroke(hr, 1, Stroke::new(1.0, theme::VIOLET), StrokeKind::Inside);
                }
                if align != Align::None {
                    p.text(
                        rect.right_top() + vec2(-4.0, 3.0),
                        egui::Align2::RIGHT_TOP,
                        align.label(),
                        egui::FontId::proportional(10.0),
                        theme::ACCENT,
                    );
                }
            }
            None if self.sel == Sel::Form => {
                ui.painter().rect_stroke(client, 0, Stroke::new(1.0, theme::VIOLET_VIF.gamma_multiply(0.6)), StrokeKind::Outside);
            }
            None => {}
        }
        ui.painter().rect_filled(form_handle.shrink(1.0), 2, theme::VIOLET_VIF);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Settings;

    /// Une image de l'interface avec les événements donnés.
    fn frame(ctx: &egui::Context, app: &mut IdeApp, time: f64, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 900.0))),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| app.designer(ui));
        });
        out.textures_delta.clear();
    }

    fn button(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }
    }

    /// Clic réaliste : survol, appui, relâchement sur des images séparées.
    fn click(ctx: &egui::Context, app: &mut IdeApp, t: &mut f64, p: Pos2) {
        for ev in [vec![egui::Event::PointerMoved(p)], vec![], vec![button(p, true)], vec![], vec![button(p, false)], vec![]] {
            *t += 0.02;
            frame(ctx, app, *t, ev);
        }
        *t += 1.0;
    }

    #[test]
    fn deposer_puis_selectionner() {
        let ctx = egui::Context::default();
        let mut app = IdeApp::with_settings(None, Settings { reopen_last: false, ..Settings::default() });
        app.new_form();
        let mut t = 0.0;
        frame(&ctx, &mut app, t, vec![]);
        app.tool = Some("Button".into());
        click(&ctx, &mut app, &mut t, pos2(200.0, 200.0));
        assert_eq!(app.form.children.len(), 1, "le bouton doit être déposé");
        assert!(app.tool.is_none());
        app.sel = Sel::Form;
        click(&ctx, &mut app, &mut t, pos2(210.0, 210.0));
        assert_eq!(app.sel, Sel::Comp(vec![0]), "un clic doit sélectionner le bouton");
    }
}
