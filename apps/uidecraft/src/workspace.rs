//! Espace de travail façon Delphi 7 : fenêtres d'outils ancrées dans des zones (gauche, droite, bas),
//! regroupées en onglets (en bas du groupe) ou flottantes dans des fenêtres séparées dont la
//! position est mémorisée. Glisser la barre de titre d'un outil pour le déplacer.

use crate::app::IdeApp;
use crate::theme;
use eframe::egui::{self, Color32, CursorIcon, Id, LayerId, Order, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    Structure,
    Inspecteur,
    Palette,
    Messages,
}

impl Tool {
    pub const ALL: [Tool; 4] = [Tool::Structure, Tool::Inspecteur, Tool::Palette, Tool::Messages];

    pub fn title(self) -> &'static str {
        match self {
            Tool::Structure => "Structure",
            Tool::Inspecteur => "Inspecteur d'objets",
            Tool::Palette => "Palette",
            Tool::Messages => "Messages",
        }
    }
    pub fn short(self) -> &'static str {
        match self {
            Tool::Structure => "Structure",
            Tool::Inspecteur => "Inspecteur",
            Tool::Palette => "Palette",
            Tool::Messages => "Messages",
        }
    }
    /// Zone d'origine (pour « Afficher » et le double-clic sur une fenêtre flottante).
    pub fn home(self) -> Side {
        match self {
            Tool::Structure | Tool::Inspecteur => Side::Left,
            Tool::Palette => Side::Right,
            Tool::Messages => Side::Bottom,
        }
    }
    fn float_size(self) -> [f32; 2] {
        match self {
            Tool::Structure => [280.0, 420.0],
            Tool::Inspecteur => [330.0, 560.0],
            Tool::Palette => [240.0, 560.0],
            Tool::Messages => [700.0, 220.0],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
    Bottom,
}

impl Side {
    pub fn label(self) -> &'static str {
        match self {
            Side::Left => "à gauche",
            Side::Right => "à droite",
            Side::Bottom => "en bas",
        }
    }
}

/// Outils empilés au même endroit : un seul visible, les autres en onglets en bas.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Group {
    pub tools: Vec<Tool>,
    pub active: usize,
    pub weight: f32,
}

impl Group {
    pub fn one(t: Tool) -> Self {
        Self { tools: vec![t], active: 0, weight: 1.0 }
    }
    pub fn active_tool(&self) -> Option<Tool> {
        self.tools.get(self.active.min(self.tools.len().saturating_sub(1))).copied()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Zone {
    pub groups: Vec<Group>,
    /// Largeur (gauche, droite) ou hauteur (bas), en points.
    pub size: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Floating {
    pub id: u64,
    pub group: Group,
    /// Position de la fenêtre sur le bureau (coordonnées écran, multi-écrans).
    pub pos: [f32; 2],
    pub size: [f32; 2],
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Layout {
    pub left: Zone,
    pub right: Zone,
    pub bottom: Zone,
    pub floating: Vec<Floating>,
    /// Fenêtre principale : position, taille, maximisée.
    pub main_pos: Option<[f32; 2]>,
    pub main_size: Option<[f32; 2]>,
    pub maximized: bool,
}

impl Default for Layout {
    fn default() -> Self {
        let mut ins = Group::one(Tool::Inspecteur);
        ins.weight = 1.7;
        Self {
            left: Zone { groups: vec![Group::one(Tool::Structure), ins], size: 290.0 },
            right: Zone { groups: vec![Group::one(Tool::Palette)], size: 220.0 },
            bottom: Zone { groups: vec![Group::one(Tool::Messages)], size: 130.0 },
            floating: Vec::new(),
            main_pos: None,
            main_size: None,
            maximized: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Loc {
    Docked(Side, usize),
    Floating(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    /// En onglet dans le groupe.
    Tab(Loc),
    /// Nouveau groupe avant / après celui-ci dans la même zone.
    Before(Side, usize),
    After(Side, usize),
    /// Nouveau groupe à la fin de la zone.
    NewGroup(Side),
}

impl Layout {
    pub fn zone(&self, s: Side) -> &Zone {
        match s {
            Side::Left => &self.left,
            Side::Right => &self.right,
            Side::Bottom => &self.bottom,
        }
    }
    pub fn zone_mut(&mut self, s: Side) -> &mut Zone {
        match s {
            Side::Left => &mut self.left,
            Side::Right => &mut self.right,
            Side::Bottom => &mut self.bottom,
        }
    }

    pub fn group(&self, loc: Loc) -> Option<&Group> {
        match loc {
            Loc::Docked(s, i) => self.zone(s).groups.get(i),
            Loc::Floating(i) => self.floating.get(i).map(|f| &f.group),
        }
    }
    pub fn group_mut(&mut self, loc: Loc) -> Option<&mut Group> {
        match loc {
            Loc::Docked(s, i) => self.zone_mut(s).groups.get_mut(i),
            Loc::Floating(i) => self.floating.get_mut(i).map(|f| &mut f.group),
        }
    }

    pub fn find(&self, t: Tool) -> Option<Loc> {
        for s in [Side::Left, Side::Right, Side::Bottom] {
            if let Some(i) = self.zone(s).groups.iter().position(|g| g.tools.contains(&t)) {
                return Some(Loc::Docked(s, i));
            }
        }
        self.floating.iter().position(|f| f.group.tools.contains(&t)).map(Loc::Floating)
    }

    pub fn visible(&self, t: Tool) -> bool {
        self.find(t).is_some()
    }

    /// Retire l'outil de partout (et les groupes / fenêtres devenus vides).
    pub fn remove(&mut self, t: Tool) {
        let fix = |g: &mut Group| {
            if let Some(i) = g.tools.iter().position(|x| *x == t) {
                g.tools.remove(i);
                if g.active >= i && g.active > 0 {
                    g.active -= 1;
                }
            }
        };
        for s in [Side::Left, Side::Right, Side::Bottom] {
            let z = self.zone_mut(s);
            z.groups.iter_mut().for_each(fix);
            z.groups.retain(|g| !g.tools.is_empty());
        }
        self.floating.iter_mut().for_each(|f| fix(&mut f.group));
        self.floating.retain(|f| !f.group.tools.is_empty());
    }

    /// Ancre l'outil à la cible.
    pub fn dock(&mut self, t: Tool, target: Target) {
        // repère : un autre outil du groupe visé, pour le retrouver après le retrait
        let anchor = |loc: Loc| self.group(loc).and_then(|g| g.tools.iter().copied().find(|x| *x != t));
        let anchor = match target {
            Target::Tab(loc) => anchor(loc),
            Target::Before(s, i) | Target::After(s, i) => anchor(Loc::Docked(s, i)),
            Target::NewGroup(_) => None,
        };
        if anchor.is_none() && !matches!(target, Target::NewGroup(_)) {
            return; // déposé sur son propre groupe : rien à faire
        }
        self.remove(t);
        match (target, anchor.and_then(|a| self.find(a))) {
            (Target::Tab(_), Some(loc)) => {
                if let Some(g) = self.group_mut(loc) {
                    g.tools.push(t);
                    g.active = g.tools.len() - 1;
                }
            }
            (Target::Before(_, _), Some(Loc::Docked(s, i))) => self.zone_mut(s).groups.insert(i, Group::one(t)),
            (Target::After(_, _), Some(Loc::Docked(s, i))) => self.zone_mut(s).groups.insert(i + 1, Group::one(t)),
            (Target::NewGroup(s), _) => self.zone_mut(s).groups.push(Group::one(t)),
            _ => self.zone_mut(t.home()).groups.push(Group::one(t)),
        }
    }

    /// Détache l'outil dans une fenêtre séparée à la position écran donnée.
    pub fn float(&mut self, t: Tool, pos: Pos2) {
        self.remove(t);
        let id = self.floating.iter().map(|f| f.id).max().unwrap_or(0) + 1;
        self.floating.push(Floating { id, group: Group::one(t), pos: [pos.x, pos.y], size: t.float_size() });
    }

    /// Affiche un outil masqué dans sa zone d'origine, ou l'amène au premier plan.
    pub fn show(&mut self, t: Tool) {
        match self.find(t) {
            Some(loc) => {
                if let Some(g) = self.group_mut(loc)
                    && let Some(i) = g.tools.iter().position(|x| *x == t)
                {
                    g.active = i;
                }
            }
            None => self.zone_mut(t.home()).groups.push(Group::one(t)),
        }
    }
}

/// Actions différées (appliquées après le dessin de l'image).
#[derive(Clone, Debug)]
pub enum DockAction {
    Dock(Tool, Target),
    Float(Tool, Pos2),
    Hide(Tool),
    Activate(Loc, usize),
}

/// État d'interface de l'ancrage (non sauvegardé).
pub struct DockUi {
    pub drag: Option<Tool>,
    pub rects: Vec<(Loc, Rect)>,
    pub central: Rect,
    /// Rectangle intérieur de la fenêtre principale sur le bureau.
    pub main_inner: Option<Rect>,
    /// Change à chaque chargement d'espace : force la taille des panneaux.
    pub generation: u64,
    pub builders: HashMap<u64, egui::ViewportBuilder>,
    pub actions: Vec<DockAction>,
}

impl Default for DockUi {
    fn default() -> Self {
        Self { drag: None, rects: Vec::new(), central: Rect::NOTHING, main_inner: None, generation: 0, builders: HashMap::new(), actions: Vec::new() }
    }
}

const HEADER_H: f32 = 22.0;
const TAB_H: f32 = 24.0;
const GAP: f32 = 6.0;

impl IdeApp {
    fn screen_pos(&self, ui: &Ui) -> Pos2 {
        let local = ui.input(|i| i.pointer.latest_pos()).unwrap_or(pos2(200.0, 200.0));
        self.dock.main_inner.map_or(local, |r| r.min + local.to_vec2())
    }

    /// Zones ancrées (à appeler avant le panneau central).
    pub fn docked_ui(&mut self, ui: &mut Ui) {
        self.dock.rects.clear();
        let generation = self.dock.generation;
        for side in [Side::Left, Side::Right, Side::Bottom] {
            if self.settings.layout.zone(side).groups.is_empty() {
                continue;
            }
            let size = self.settings.layout.zone(side).size;
            let id = format!("zone-{side:?}-{generation}");
            let panel = match side {
                Side::Left => egui::Panel::left(id),
                Side::Right => egui::Panel::right(id),
                Side::Bottom => egui::Panel::bottom(id),
            };
            let range = if side == Side::Bottom { 60.0..=700.0 } else { 160.0..=760.0 };
            let style = ui.style().clone();
            let r = panel
                .resizable(true)
                .default_size(size)
                .size_range(range)
                .frame(egui::Frame::side_top_panel(&style).inner_margin(3))
                .show(ui, |ui| self.zone_ui(ui, side));
            let new = if side == Side::Bottom { r.response.rect.height() } else { r.response.rect.width() };
            if (new - size).abs() > 0.5 {
                self.settings.layout.zone_mut(side).size = new;
            }
        }
    }

    fn zone_ui(&mut self, ui: &mut Ui, side: Side) {
        let rect = ui.available_rect_before_wrap();
        ui.allocate_rect(rect, Sense::hover());
        let groups = self.settings.layout.zone(side).groups.clone();
        let n = groups.len();
        let vertical = side != Side::Bottom;
        let full = if vertical { rect.height() } else { rect.width() };
        let total = (full - GAP * (n.saturating_sub(1)) as f32).max(10.0);
        let wsum: f32 = groups.iter().map(|g| g.weight.max(0.05)).sum();
        let mut at = if vertical { rect.min.y } else { rect.min.x };
        for (i, g) in groups.iter().enumerate() {
            let len = total * g.weight.max(0.05) / wsum;
            let grect = if vertical {
                Rect::from_min_size(pos2(rect.min.x, at), vec2(rect.width(), len))
            } else {
                Rect::from_min_size(pos2(at, rect.min.y), vec2(len, rect.height()))
            };
            self.group_ui(ui, grect, Loc::Docked(side, i));
            at += len;
            if i + 1 < n {
                let sp = if vertical {
                    Rect::from_min_size(pos2(rect.min.x, at), vec2(rect.width(), GAP))
                } else {
                    Rect::from_min_size(pos2(at, rect.min.y), vec2(GAP, rect.height()))
                };
                let resp = ui.interact(sp, ui.make_persistent_id(("separateur", side, i)), Sense::drag());
                if resp.hovered() || resp.dragged() {
                    ui.ctx().set_cursor_icon(if vertical { CursorIcon::ResizeVertical } else { CursorIcon::ResizeHorizontal });
                    ui.painter().rect_filled(sp.shrink(1.0), 2, theme::VIOLET.gamma_multiply(0.5));
                }
                if resp.dragged() {
                    let d = if vertical { resp.drag_delta().y } else { resp.drag_delta().x };
                    let dw = d / total * wsum;
                    let z = self.settings.layout.zone_mut(side);
                    let (a, b) = (z.groups[i].weight + dw, z.groups[i + 1].weight - dw);
                    let min = 0.08 * wsum;
                    if a > min && b > min {
                        z.groups[i].weight = a;
                        z.groups[i + 1].weight = b;
                    }
                }
                at += GAP;
            }
        }
    }

    /// Un groupe d'outils : barre de titre, contenu, onglets en bas.
    pub fn group_ui(&mut self, ui: &mut Ui, rect: Rect, loc: Loc) {
        let Some(g) = self.settings.layout.group(loc).cloned() else { return };
        let Some(tool) = g.active_tool() else { return };
        if matches!(loc, Loc::Docked(..)) {
            self.dock.rects.push((loc, rect));
        }
        let docked = matches!(loc, Loc::Docked(..));
        // partie réellement visible (le panneau rogne quelques points à droite) : les boutons y restent entiers
        let right = rect.max.x.min(ui.clip_rect().max.x) - 3.0;
        let header = Rect::from_min_max(rect.min, pos2(right, rect.min.y + HEADER_H));
        let tabs_h = if g.tools.len() > 1 { TAB_H } else { 0.0 };
        let content = Rect::from_min_max(pos2(rect.min.x, header.max.y + 3.0), pos2(rect.max.x, rect.max.y - tabs_h));

        // --- barre de titre
        let dragging_me = self.dock.drag == Some(tool);
        let fill = if dragging_me { theme::VIOLET } else { theme::VIOLET_FONCE.gamma_multiply(0.75) };
        ui.painter().rect_filled(header, 3, fill);
        ui.painter().text(
            header.left_center() + vec2(8.0, 0.0),
            egui::Align2::LEFT_CENTER,
            tool.title(),
            egui::FontId::proportional(13.0),
            Color32::WHITE,
        );
        let close_r = Rect::from_min_size(pos2(header.max.x - 22.0, header.min.y + 1.0), vec2(20.0, 20.0));
        // 📌 est plus large sous Windows (émoji en couleur) : on lui réserve 30 points et on le rogne
        let pin_r = Rect::from_min_max(pos2(close_r.min.x - 32.0, header.min.y + 1.0), pos2(close_r.min.x - 2.0, header.min.y + 21.0));
        let grip = Rect::from_min_max(header.min, pos2(pin_r.min.x - 2.0, header.max.y));
        let hresp = ui.interact(grip, ui.make_persistent_id(("entete", tool)), Sense::click_and_drag());
        let tip = if docked {
            "Glisser pour ancrer ailleurs ou détacher ; double-clic : fenêtre séparée"
        } else {
            "Double-clic : ré-ancrer ; 📌 : ancrer où l'on veut"
        };
        let hresp = hresp.on_hover_text(tip);
        if hresp.hovered() && docked {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        if docked && hresp.drag_started() {
            self.dock.drag = Some(tool);
        }
        if hresp.double_clicked() {
            if docked {
                let p = self.screen_pos(ui);
                self.dock.actions.push(DockAction::Float(tool, p - vec2(40.0, 10.0)));
            } else {
                self.dock.actions.push(DockAction::Dock(tool, Target::NewGroup(tool.home())));
            }
        }
        let mut pin_ui = ui.new_child(UiBuilder::new().max_rect(pin_r));
        pin_ui.set_clip_rect(pin_r.intersect(ui.clip_rect()));
        pin_ui.menu_button(RichText::new("📌").color(Color32::WHITE), |ui| {
            for s in [Side::Left, Side::Right, Side::Bottom] {
                if ui.button(format!("Ancrer {}", s.label())).clicked() {
                    self.dock.actions.push(DockAction::Dock(tool, Target::NewGroup(s)));
                }
            }
            let others: Vec<Tool> =
                Tool::ALL.iter().copied().filter(|t| *t != tool && self.settings.layout.visible(*t) && !g.tools.contains(t)).collect();
            if !others.is_empty() {
                ui.menu_button("Grouper en onglet avec", |ui| {
                    for o in others {
                        if ui.button(o.title()).clicked()
                            && let Some(l) = self.settings.layout.find(o)
                        {
                            self.dock.actions.push(DockAction::Dock(tool, Target::Tab(l)));
                        }
                    }
                });
            }
            ui.separator();
            if docked && ui.button("Détacher (fenêtre séparée)").clicked() {
                let p = self.dock.main_inner.map_or(pos2(300.0, 200.0), |r| r.center() - vec2(150.0, 200.0));
                self.dock.actions.push(DockAction::Float(tool, p));
            }
            if ui.button("Masquer").clicked() {
                self.dock.actions.push(DockAction::Hide(tool));
            }
        });
        // ✕ dessiné en dernier : toujours au premier plan
        let close = ui.interact(close_r, ui.make_persistent_id(("masquer", tool)), Sense::click()).on_hover_text("Masquer");
        if close.hovered() {
            ui.painter().rect_filled(close_r.shrink(1.0), 3, Color32::from_white_alpha(40));
        }
        ui.painter().text(close_r.center(), egui::Align2::CENTER_CENTER, "✕", egui::FontId::proportional(13.0), Color32::WHITE);
        if close.clicked() {
            self.dock.actions.push(DockAction::Hide(tool));
        }

        // --- contenu
        let mut cui = ui.new_child(
            UiBuilder::new().max_rect(content.shrink2(vec2(4.0, 0.0))).layout(egui::Layout::top_down(egui::Align::Min)).id_salt(("outil", tool)),
        );
        cui.set_clip_rect(content.intersect(ui.clip_rect()));
        self.tool_ui(&mut cui, tool);

        // --- onglets en bas (comme Delphi 7)
        if g.tools.len() > 1 {
            let bar = Rect::from_min_max(pos2(rect.min.x, rect.max.y - TAB_H), rect.max);
            ui.painter().hline(bar.x_range(), bar.min.y, ui.visuals().widgets.noninteractive.bg_stroke);
            let mut x = bar.min.x + 2.0;
            for (i, t) in g.tools.iter().enumerate() {
                let galley = ui.painter().layout_no_wrap(t.short().to_owned(), egui::FontId::proportional(12.5), ui.visuals().text_color());
                let w = galley.size().x + 18.0;
                let tr = Rect::from_min_size(pos2(x, bar.min.y), vec2(w, TAB_H - 2.0));
                let resp = ui.interact(tr, ui.make_persistent_id(("onglet", *t)), Sense::click_and_drag());
                let on = i == g.active.min(g.tools.len() - 1);
                let fill = if on {
                    theme::VIOLET.gamma_multiply(0.55)
                } else if resp.hovered() {
                    ui.visuals().widgets.hovered.weak_bg_fill
                } else {
                    ui.visuals().widgets.inactive.weak_bg_fill
                };
                ui.painter().rect_filled(tr, egui::CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 }, fill);
                ui.painter().galley(tr.min + vec2(9.0, 4.0), galley, ui.visuals().text_color());
                if resp.clicked() {
                    self.dock.actions.push(DockAction::Activate(loc, i));
                }
                if docked && resp.drag_started() {
                    self.dock.drag = Some(*t);
                }
                x += w + 2.0;
            }
        }
    }

    /// Cible de dépôt sous le pointeur (coordonnées de la fenêtre principale).
    fn drop_target(&self, p: Pos2) -> Option<(Target, Rect)> {
        for (loc, r) in &self.dock.rects {
            if !r.contains(p) {
                continue;
            }
            let Loc::Docked(side, gi) = *loc else { continue };
            let (frac, before, after) = if side == Side::Bottom {
                let f = (p.x - r.min.x) / r.width();
                (f, Rect::from_min_max(r.min, pos2(r.center().x, r.max.y)), Rect::from_min_max(pos2(r.center().x, r.min.y), r.max))
            } else {
                let f = (p.y - r.min.y) / r.height();
                (f, Rect::from_min_max(r.min, pos2(r.max.x, r.center().y)), Rect::from_min_max(pos2(r.min.x, r.center().y), r.max))
            };
            return Some(if frac < 0.25 {
                (Target::Before(side, gi), before)
            } else if frac > 0.75 {
                (Target::After(side, gi), after)
            } else {
                (Target::Tab(*loc), *r)
            });
        }
        let c = self.dock.central;
        if c.contains(p) {
            if p.x < c.min.x + 70.0 {
                return Some((Target::NewGroup(Side::Left), Rect::from_min_size(c.min, vec2(240.0, c.height()))));
            }
            if p.x > c.max.x - 70.0 {
                return Some((Target::NewGroup(Side::Right), Rect::from_min_max(pos2(c.max.x - 240.0, c.min.y), c.max)));
            }
            if p.y > c.max.y - 60.0 {
                return Some((Target::NewGroup(Side::Bottom), Rect::from_min_max(pos2(c.min.x, c.max.y - 160.0), c.max)));
            }
        }
        None
    }

    /// Aperçu et fin du glisser-déposer d'un outil.
    pub fn dock_drag_ui(&mut self, ctx: &egui::Context) {
        let Some(tool) = self.dock.drag else { return };
        let (pos, down) = ctx.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
        let inside = pos.is_some_and(|p| ctx.content_rect().contains(p));
        let target = pos.filter(|_| inside).and_then(|p| self.drop_target(p));
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("ancrage-apercu")));
        if let Some((_, r)) = &target {
            painter.rect_filled(*r, 4, theme::VIOLET.gamma_multiply(0.30));
            painter.rect_stroke(*r, 4, Stroke::new(2.0, theme::VIOLET_VIF), StrokeKind::Inside);
        }
        if let Some(p) = pos {
            let txt = match target {
                Some((Target::Tab(_), _)) => format!("{} : en onglet", tool.short()),
                Some((Target::NewGroup(s), _)) => format!("{} : ancrer {}", tool.short(), s.label()),
                Some(_) => format!("{} : au-dessus / en dessous", tool.short()),
                None => format!("{} : fenêtre séparée", tool.short()),
            };
            let g = painter.layout_no_wrap(txt, egui::FontId::proportional(12.0), Color32::WHITE);
            let r = Rect::from_min_size(p + vec2(14.0, 12.0), g.size() + Vec2::splat(8.0));
            painter.rect_filled(r, 4, theme::VIOLET_FONCE);
            painter.galley(r.min + Vec2::splat(4.0), g, Color32::WHITE);
        }
        ctx.set_cursor_icon(CursorIcon::Grabbing);
        if !down {
            self.dock.drag = None;
            match target {
                Some((t, _)) => self.dock.actions.push(DockAction::Dock(tool, t)),
                None => {
                    let local = pos.unwrap_or(pos2(200.0, 200.0));
                    let p = self.dock.main_inner.map_or(local, |r| r.min + local.to_vec2());
                    self.dock.actions.push(DockAction::Float(tool, p - vec2(40.0, 10.0)));
                }
            }
        }
    }

    /// Fenêtres d'outils flottantes : de vraies fenêtres du système, déplaçables sur tous les écrans.
    pub fn floating_ui(&mut self, ctx: &egui::Context) {
        let mut hide = Vec::new();
        for i in 0..self.settings.layout.floating.len() {
            let fl = self.settings.layout.floating[i].clone();
            let Some(active) = fl.group.active_tool() else { continue };
            let title = format!("{} - UIdeCraft", active.title());
            let b = self.dock.builders.entry(fl.id).or_insert_with(|| {
                egui::ViewportBuilder::default()
                    .with_title(title.clone())
                    .with_position(fl.pos)
                    .with_inner_size(fl.size)
                    .with_min_inner_size([180.0, 120.0])
                    .with_icon(std::sync::Arc::new(theme::icon()))
            });
            if b.title.as_deref() != Some(title.as_str()) {
                b.title = Some(title.clone());
            }
            let builder = b.clone();
            let vid = egui::ViewportId::from_hash_of(("uidecraft-outil", fl.id));
            let fill = ctx.global_style().visuals.panel_fill;
            let (outer, inner, close) = ctx.show_viewport_immediate(vid, builder, |ui, _| {
                egui::CentralPanel::default().frame(egui::Frame::new().fill(fill).inner_margin(3)).show(ui, |ui| {
                    let r = ui.available_rect_before_wrap();
                    ui.allocate_rect(r, Sense::hover());
                    self.group_ui(ui, r, Loc::Floating(i));
                });
                ui.input(|inp| (inp.viewport().outer_rect, inp.viewport().inner_rect, inp.viewport().close_requested()))
            });
            if let Some(f) = self.settings.layout.floating.get_mut(i) {
                if let Some(o) = outer {
                    f.pos = [o.min.x, o.min.y];
                }
                if let Some(r) = inner {
                    f.size = [r.width(), r.height()];
                }
            }
            if close {
                hide.extend(fl.group.tools.iter().copied());
            }
        }
        for t in hide {
            self.dock.actions.push(DockAction::Hide(t));
        }
    }

    pub fn apply_dock_actions(&mut self) {
        for a in std::mem::take(&mut self.dock.actions) {
            let l = &mut self.settings.layout;
            match a {
                DockAction::Dock(t, target) => l.dock(t, target),
                DockAction::Float(t, p) => l.float(t, p),
                DockAction::Hide(t) => l.remove(t),
                DockAction::Activate(loc, i) => {
                    if let Some(g) = l.group_mut(loc) {
                        g.active = i;
                    }
                }
            }
        }
        // fenêtres flottantes disparues : oublier leur constructeur
        let ids: Vec<u64> = self.settings.layout.floating.iter().map(|f| f.id).collect();
        self.dock.builders.retain(|k, _| ids.contains(k));
    }

    pub fn tool_ui(&mut self, ui: &mut Ui, tool: Tool) {
        match tool {
            Tool::Structure => self.structure_ui(ui),
            Tool::Inspecteur => self.inspector(ui),
            Tool::Palette => self.palette_ui(ui),
            Tool::Messages => self.log_panel(ui),
        }
    }

    /// Charge une disposition (espace de travail) : panneaux, fenêtres flottantes et fenêtre principale.
    pub fn apply_layout(&mut self, ctx: &egui::Context, l: crate::workspace::Layout) {
        self.settings.layout = l;
        self.dock.generation += 1;
        self.dock.builders.clear();
        let l = &self.settings.layout;
        if l.maximized {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            if let Some(p) = l.main_pos {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos2(p[0], p[1])));
            }
            if let Some(s) = l.main_size {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(s[0], s[1])));
            }
        }
    }

    /// Mémorise la position de la fenêtre principale dans la disposition courante.
    pub fn track_main_window(&mut self, ctx: &egui::Context) {
        let (outer, inner, maxi) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect, i.viewport().maximized));
        self.dock.main_inner = inner;
        let l = &mut self.settings.layout;
        l.maximized = maxi.unwrap_or(false);
        if !l.maximized {
            if let Some(o) = outer {
                l.main_pos = Some([o.min.x, o.min.y]);
            }
            if let Some(r) = inner {
                l.main_size = Some([r.width(), r.height()]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_en_onglet_et_retour() {
        let mut l = Layout::default();
        // palette en onglet avec l'inspecteur
        let ins = l.find(Tool::Inspecteur).unwrap_or_else(|| panic!());
        l.dock(Tool::Palette, Target::Tab(ins));
        assert!(l.right.groups.is_empty());
        let g = l.group(l.find(Tool::Palette).unwrap_or_else(|| panic!())).cloned().unwrap_or_else(|| panic!());
        assert_eq!(g.tools, vec![Tool::Inspecteur, Tool::Palette]);
        assert_eq!(g.active, 1);
        // détacher puis ré-ancrer à droite
        l.float(Tool::Palette, pos2(10.0, 10.0));
        assert_eq!(l.floating.len(), 1);
        assert_eq!(l.find(Tool::Palette), Some(Loc::Floating(0)));
        l.dock(Tool::Palette, Target::NewGroup(Side::Right));
        assert!(l.floating.is_empty());
        assert_eq!(l.find(Tool::Palette), Some(Loc::Docked(Side::Right, 0)));
        // au-dessus de la structure
        l.dock(Tool::Messages, Target::Before(Side::Left, 0));
        assert_eq!(l.find(Tool::Messages), Some(Loc::Docked(Side::Left, 0)));
        assert!(l.bottom.groups.is_empty());
        // déposer sur soi-même : rien
        let before = l.clone();
        l.dock(Tool::Messages, Target::Tab(Loc::Docked(Side::Left, 0)));
        assert_eq!(l, before);
        // masquer / afficher
        l.remove(Tool::Structure);
        assert!(!l.visible(Tool::Structure));
        l.show(Tool::Structure);
        assert!(l.visible(Tool::Structure));
    }

    #[test]
    fn serialisation() {
        let l = Layout::default();
        let s = ron::to_string(&l).unwrap_or_default();
        let back: Layout = ron::from_str(&s).unwrap_or_default();
        assert_eq!(l, back);
    }
}
