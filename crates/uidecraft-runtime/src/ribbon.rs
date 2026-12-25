//! Ruban (menu en bandeau) façon SolidCraft / DraftSight, réutilisable par toutes les applis FeBe.
//!
//! - à gauche, un grand bouton d'espace de travail (« Conception ⌄ ») avec son menu ;
//! - des onglets ; un double-clic sur un onglet replie / déplie le ruban ;
//! - des groupes séparés par un trait, nommés en bas, avec un éventuel lanceur ⌄ ;
//! - de grands boutons (icône, libellé dessous) et des piles de trois petits boutons ;
//! - des boutons à menu déroulant.
//!
//! Le ruban est reconstruit à chaque image (états actif / coché à jour) ; seul [`RibbonState`]
//! est conservé par l'appli. [`show`] renvoie l'identifiant de la commande cliquée.

use crate::icons::{IconStyle, paint_icon};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Id, Order, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

#[derive(Clone, Debug, Default)]
pub struct RibbonButton {
    pub id: String,
    pub label: String,
    /// Nom d'icône (voir [`crate::icons::NAMES`]) ; vide = sans icône.
    pub icon: String,
    pub tooltip: String,
    pub enabled: bool,
    pub checked: bool,
    /// Non vide : bouton à menu déroulant.
    pub menu: Vec<RibbonButton>,
    /// Trait de séparation (dans un menu).
    pub separator: bool,
}

impl RibbonButton {
    pub fn new(id: impl Into<String>, label: impl Into<String>, icon: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), icon: icon.into(), enabled: true, ..Default::default() }
    }
    pub fn separator() -> Self {
        Self { separator: true, enabled: true, ..Default::default() }
    }
    pub fn tip(mut self, t: impl Into<String>) -> Self {
        self.tooltip = t.into();
        self
    }
    pub fn enabled(mut self, b: bool) -> Self {
        self.enabled = b;
        self
    }
    pub fn checked(mut self, b: bool) -> Self {
        self.checked = b;
        self
    }
    pub fn menu(mut self, items: Vec<RibbonButton>) -> Self {
        self.menu = items;
        self
    }
}

pub enum RibbonItem {
    Large(RibbonButton),
    /// Jusqu'à trois petits boutons empilés.
    Stack(Vec<RibbonButton>),
}

pub struct RibbonGroup {
    pub title: String,
    pub items: Vec<RibbonItem>,
    /// Identifiant renvoyé par le petit ⌄ du titre (options du groupe), s'il y en a un.
    pub launcher: Option<String>,
}

impl RibbonGroup {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), items: Vec::new(), launcher: None }
    }
    pub fn large(mut self, b: RibbonButton) -> Self {
        self.items.push(RibbonItem::Large(b));
        self
    }
    /// Ajoute des petits boutons, empilés par trois.
    pub fn small(mut self, list: Vec<RibbonButton>) -> Self {
        for chunk in list.chunks(3) {
            self.items.push(RibbonItem::Stack(chunk.to_vec()));
        }
        self
    }
    pub fn launcher(mut self, id: impl Into<String>) -> Self {
        self.launcher = Some(id.into());
        self
    }
}

pub struct RibbonTab {
    pub title: String,
    pub groups: Vec<RibbonGroup>,
}

impl RibbonTab {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), groups: Vec::new() }
    }
    pub fn group(mut self, g: RibbonGroup) -> Self {
        self.groups.push(g);
        self
    }
}

/// Grand bouton à gauche du ruban (espace de travail / atelier).
pub struct RibbonLead {
    pub icon: String,
    pub title: String,
    pub subtitle: String,
    pub menu: Vec<RibbonButton>,
}

/// État conservé par l'appli d'une image à l'autre.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct RibbonState {
    pub active: usize,
    pub collapsed: bool,
    #[serde(skip)]
    pub open_menu: Option<String>,
}

/// Le menu ouvert n'est pas un réglage : il n'entre pas dans la comparaison.
impl PartialEq for RibbonState {
    fn eq(&self, o: &Self) -> bool {
        self.active == o.active && self.collapsed == o.collapsed
    }
}

pub const TAB_H: f32 = 28.0;
pub const BODY_H: f32 = 94.0;
const TITLE_H: f32 = 16.0;
const LARGE_W: f32 = 58.0;
const SMALL_H: f32 = 23.0;
/// Largeur des flèches de défilement, affichées seulement quand un onglet dépasse.
const ARROW_W: f32 = 20.0;

fn style(ui: &Ui, enabled: bool) -> IconStyle {
    let mut st = IconStyle::default();
    if !ui.visuals().dark_mode {
        st.stroke = Color32::from_rgb(76, 29, 149);
    }
    if enabled { st } else { st.dimmed() }
}

fn text_color(ui: &Ui, enabled: bool) -> Color32 {
    let c = ui.visuals().text_color();
    if enabled { c } else { c.gamma_multiply(0.4) }
}

/// Fond d'un bouton selon l'état (survol, coché, enfoncé).
fn button_bg(ui: &Ui, rect: Rect, resp: &Response, b: &RibbonButton, open: bool) {
    let v = ui.visuals();
    let fill = if b.checked || open {
        Some(v.selection.bg_fill.gamma_multiply(0.45))
    } else if b.enabled && resp.is_pointer_button_down_on() {
        Some(v.widgets.active.weak_bg_fill.gamma_multiply(0.7))
    } else if b.enabled && resp.hovered() {
        Some(v.widgets.hovered.weak_bg_fill)
    } else {
        None
    };
    if let Some(f) = fill {
        ui.painter().rect_filled(rect, 4, f);
    }
    if b.checked {
        ui.painter().rect_stroke(rect, 4, Stroke::new(1.0, v.selection.bg_fill), StrokeKind::Inside);
    }
}

fn hover_tip(resp: Response, b: &RibbonButton) -> Response {
    if b.tooltip.is_empty() { resp } else { resp.on_hover_text(format!("{}\n{}", b.label.replace('\n', " "), b.tooltip)) }
}

/// Petit chevron ⌄ dessiné.
fn chevron(p: &egui::Painter, c: Pos2, size: f32, col: Color32) {
    p.line_segment([c + vec2(-size, -size * 0.5), c + vec2(0.0, size * 0.5)], Stroke::new(1.3, col));
    p.line_segment([c + vec2(size, -size * 0.5), c + vec2(0.0, size * 0.5)], Stroke::new(1.3, col));
}

/// Menu déroulant sous `anchor` ; renvoie l'élément cliqué. Ferme le menu au clic ailleurs.
fn dropdown(ui: &Ui, state: &mut RibbonState, key: &str, anchor: Rect, items: &[RibbonButton]) -> Option<String> {
    if state.open_menu.as_deref() != Some(key) {
        return None;
    }
    let mut clicked = None;
    let area = egui::Area::new(Id::unique(("ruban-menu", key))).order(Order::Foreground).fixed_pos(anchor.left_bottom() + vec2(0.0, 2.0)).show(
        ui.ctx(),
        |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                let w = items
                    .iter()
                    .map(|it| ui.fonts_mut(|f| f.layout_no_wrap(it.label.clone(), FontId::proportional(13.0), Color32::WHITE).size().x) + 46.0)
                    .fold(anchor.width().max(160.0), f32::max);
                ui.set_width(w);
                for it in items {
                    if it.separator {
                        ui.separator();
                        continue;
                    }
                    let h = 24.0;
                    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), if it.enabled { Sense::click() } else { Sense::hover() });
                    button_bg(ui, rect, &resp, it, false);
                    if !it.icon.is_empty() {
                        paint_icon(ui.painter(), Rect::from_min_size(rect.min + vec2(4.0, 4.0), Vec2::splat(16.0)), &it.icon, &style(ui, it.enabled));
                    }
                    ui.painter().text(
                        rect.left_center() + vec2(26.0, 0.0),
                        Align2::LEFT_CENTER,
                        &it.label,
                        FontId::proportional(13.0),
                        text_color(ui, it.enabled),
                    );
                    if it.checked {
                        ui.painter().text(
                            rect.right_center() - vec2(8.0, 0.0),
                            Align2::RIGHT_CENTER,
                            "●",
                            FontId::proportional(9.0),
                            ui.visuals().selection.bg_fill,
                        );
                    }
                    let resp = hover_tip(resp, it);
                    if resp.clicked() {
                        clicked = Some(it.id.clone());
                    }
                }
            });
        },
    );
    let outside = ui.input(|i| i.pointer.any_pressed()) && !area.response.hovered() && !area.response.contains_pointer();
    if clicked.is_some() || (outside && !anchor.contains(ui.input(|i| i.pointer.interact_pos()).unwrap_or_default())) {
        state.open_menu = None;
    }
    clicked
}

/// Ouvre / ferme le menu `key` au clic sur le bouton.
fn toggle_menu(state: &mut RibbonState, key: &str) {
    if state.open_menu.as_deref() == Some(key) {
        state.open_menu = None;
    } else {
        state.open_menu = Some(key.to_owned());
    }
}

fn large_button(ui: &mut Ui, state: &mut RibbonState, b: &RibbonButton) -> Option<String> {
    let font = FontId::proportional(12.0);
    let galley = ui.painter().layout(b.label.clone(), font, text_color(ui, b.enabled), LARGE_W + 14.0);
    let w = (galley.size().x + 12.0).max(LARGE_W);
    let h = BODY_H - TITLE_H - 6.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), if b.enabled { Sense::click() } else { Sense::hover() });
    let open = state.open_menu.as_deref() == Some(b.id.as_str());
    button_bg(ui, rect, &resp, b, open);
    let icon_r = Rect::from_center_size(pos2(rect.center().x, rect.min.y + 22.0), Vec2::splat(30.0));
    paint_icon(ui.painter(), icon_r, &b.icon, &style(ui, b.enabled));
    let gpos = pos2(rect.center().x - galley.size().x / 2.0, icon_r.max.y + 5.0);
    let gh = galley.size().y;
    ui.painter().galley(gpos, galley, text_color(ui, b.enabled));
    if !b.menu.is_empty() {
        chevron(ui.painter(), pos2(rect.center().x, gpos.y + gh + 5.0), 3.5, text_color(ui, b.enabled));
    }
    if resp.hovered() && b.enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let resp = hover_tip(resp, b);
    let mut out = None;
    if resp.clicked() {
        if b.menu.is_empty() {
            out = Some(b.id.clone());
        } else {
            toggle_menu(state, &b.id);
        }
    }
    out.or_else(|| dropdown(ui, state, &b.id, rect, &b.menu))
}

fn small_button(ui: &mut Ui, state: &mut RibbonState, b: &RibbonButton, width: f32) -> Option<String> {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, SMALL_H), if b.enabled { Sense::click() } else { Sense::hover() });
    let open = state.open_menu.as_deref() == Some(b.id.as_str());
    button_bg(ui, rect, &resp, b, open);
    paint_icon(ui.painter(), Rect::from_min_size(rect.min + vec2(4.0, 3.5), Vec2::splat(16.0)), &b.icon, &style(ui, b.enabled));
    ui.painter().text(rect.left_center() + vec2(25.0, 0.0), Align2::LEFT_CENTER, &b.label, FontId::proportional(12.5), text_color(ui, b.enabled));
    if !b.menu.is_empty() {
        chevron(ui.painter(), rect.right_center() - vec2(8.0, 0.0), 3.0, text_color(ui, b.enabled));
    }
    let resp = hover_tip(resp, b);
    let mut out = None;
    if resp.clicked() {
        if b.menu.is_empty() {
            out = Some(b.id.clone());
        } else {
            toggle_menu(state, &b.id);
        }
    }
    out.or_else(|| dropdown(ui, state, &b.id, rect, &b.menu))
}

fn small_width(ui: &Ui, list: &[RibbonButton]) -> f32 {
    list.iter()
        .map(|b| {
            ui.fonts_mut(|f| f.layout_no_wrap(b.label.clone(), FontId::proportional(12.5), Color32::WHITE).size().x)
                + 34.0
                + if b.menu.is_empty() { 0.0 } else { 12.0 }
        })
        .fold(70.0, f32::max)
}

fn group_ui(ui: &mut Ui, state: &mut RibbonState, g: &RibbonGroup) -> Option<String> {
    let mut out = None;
    let top = ui.cursor().min;
    let inner = ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
        for it in &g.items {
            let r = match it {
                RibbonItem::Large(b) => large_button(ui, state, b),
                RibbonItem::Stack(list) => {
                    let w = small_width(ui, list);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                        let mut r = None;
                        for b in list {
                            r = r.or(small_button(ui, state, b, w));
                        }
                        r
                    })
                    .inner
                }
            };
            if out.is_none() {
                out = r;
            }
        }
    });
    // titre du groupe (et lanceur ⌄)
    let w = inner
        .response
        .rect
        .width()
        .max(ui.fonts_mut(|f| f.layout_no_wrap(g.title.clone(), FontId::proportional(11.5), Color32::WHITE).size().x) + 24.0);
    let title_r = Rect::from_min_size(pos2(top.x, top.y + BODY_H - TITLE_H - 4.0), vec2(w, TITLE_H));
    let weak = ui.visuals().weak_text_color();
    ui.painter().text(title_r.center(), Align2::CENTER_CENTER, &g.title, FontId::proportional(11.5), weak);
    if let Some(l) = &g.launcher {
        let lr = Rect::from_center_size(title_r.right_center() - vec2(8.0, 0.0), Vec2::splat(14.0));
        let resp = ui.interact(lr, Id::unique(("ruban-lanceur", l)), Sense::click()).on_hover_text("Options du groupe");
        if resp.hovered() {
            ui.painter().rect_filled(lr, 3, ui.visuals().widgets.hovered.weak_bg_fill);
        }
        chevron(ui.painter(), lr.center(), 3.0, weak);
        if resp.clicked() {
            out = Some(l.clone());
        }
    }
    // largeur minimale = titre
    let used = inner.response.rect.width();
    if w > used {
        ui.add_space(w - used);
    }
    out
}

/// Flèche de défilement du ruban (`dir` = -1 à gauche, 1 à droite). Renvoie vrai au clic.
fn scroll_arrow(ui: &Ui, rect: Rect, dir: f32, enabled: bool) -> bool {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let resp = ui.interact(rect, Id::unique(("ruban-fleche", dir > 0.0)), sense);
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, 4, ui.visuals().widgets.hovered.weak_bg_fill);
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let (c, st) = (rect.center(), Stroke::new(1.6, text_color(ui, enabled)));
    ui.painter().line_segment([c + vec2(-2.5 * dir, -6.0), c + vec2(2.5 * dir, 0.0)], st);
    ui.painter().line_segment([c + vec2(2.5 * dir, 0.0), c + vec2(-2.5 * dir, 6.0)], st);
    resp.on_hover_text(if dir > 0.0 { "Voir la suite" } else { "Revenir en arrière" }).clicked()
}

/// Nouvelle position après un clic sur une flèche : presque une largeur visible, sans dépasser.
fn scrolled(offset: f32, dir: f32, view_w: f32, content_w: f32) -> f32 {
    (offset + dir * view_w * 0.8).clamp(0.0, (content_w - view_w).max(0.0))
}

/// Bouton d'espace de travail, à gauche.
fn lead_ui(ui: &mut Ui, state: &mut RibbonState, lead: &RibbonLead, height: f32) -> Option<String> {
    let w = 96.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, height), Sense::click());
    let open = state.open_menu.as_deref() == Some("__espace");
    let v = ui.visuals();
    let fill = if open {
        v.selection.bg_fill.gamma_multiply(0.45)
    } else if resp.hovered() {
        v.widgets.hovered.weak_bg_fill
    } else {
        v.faint_bg_color
    };
    ui.painter().rect(rect.shrink(2.0), 6, fill, Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color), StrokeKind::Inside);
    let collapsed = height < 60.0;
    if collapsed {
        paint_icon(ui.painter(), Rect::from_min_size(rect.min + vec2(8.0, (height - 18.0) / 2.0), Vec2::splat(18.0)), &lead.icon, &style(ui, true));
        ui.painter().text(rect.left_center() + vec2(30.0, 0.0), Align2::LEFT_CENTER, &lead.title, FontId::proportional(12.5), v.text_color());
    } else {
        paint_icon(ui.painter(), Rect::from_center_size(pos2(rect.center().x, rect.min.y + 30.0), Vec2::splat(32.0)), &lead.icon, &style(ui, true));
        ui.painter().text(
            pos2(rect.center().x, rect.min.y + 58.0),
            Align2::CENTER_CENTER,
            &lead.title,
            FontId::proportional(13.5),
            v.strong_text_color(),
        );
        let sub = format!("{} ", lead.subtitle);
        let g = ui.painter().layout_no_wrap(sub, FontId::proportional(11.0), v.weak_text_color());
        let x = rect.center().x - (g.size().x + 8.0) / 2.0;
        let y = rect.min.y + 74.0;
        let gw = g.size().x;
        ui.painter().galley(pos2(x, y), g, v.weak_text_color());
        chevron(ui.painter(), pos2(x + gw + 4.0, y + 7.0), 3.0, v.weak_text_color());
    }
    let resp = resp.on_hover_text("Espace de travail");
    if resp.clicked() {
        toggle_menu(state, "__espace");
    }
    dropdown(ui, state, "__espace", rect, &lead.menu)
}

/// Dessine le ruban dans la largeur de `ui`. Renvoie l'identifiant de la commande cliquée.
pub fn show(ui: &mut Ui, state: &mut RibbonState, lead: Option<&RibbonLead>, tabs: &[RibbonTab]) -> Option<String> {
    if tabs.is_empty() {
        return None;
    }
    state.active = state.active.min(tabs.len() - 1);
    let mut out = None;
    let height = if state.collapsed { TAB_H } else { TAB_H + BODY_H };
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
        if let Some(l) = lead {
            out = lead_ui(ui, state, l, height);
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            // --- onglets
            let full_w = ui.available_width();
            let (bar, _) = ui.allocate_exact_size(vec2(full_w, TAB_H), Sense::hover());
            let mut x = bar.min.x + 2.0;
            for (i, t) in tabs.iter().enumerate() {
                let g = ui.painter().layout_no_wrap(t.title.clone(), FontId::proportional(13.0), ui.visuals().text_color());
                let r = Rect::from_min_size(pos2(x, bar.min.y + 3.0), vec2(g.size().x + 26.0, TAB_H - 6.0));
                let resp = ui.interact(r, Id::unique(("ruban-onglet", i, &t.title)), Sense::click());
                let active = i == state.active;
                let v = ui.visuals();
                let (fill, tc) = if active && !state.collapsed {
                    (Some(v.selection.bg_fill), Color32::WHITE)
                } else if resp.hovered() {
                    (Some(v.widgets.hovered.weak_bg_fill), v.text_color())
                } else {
                    (None, v.text_color())
                };
                if let Some(f) = fill {
                    ui.painter().rect_filled(r, CornerRadius::same(5), f);
                }
                ui.painter().galley(r.center() - g.size() / 2.0, g, tc);
                let resp = resp.on_hover_text("Double-clic : replier / déplier le ruban");
                if resp.double_clicked() {
                    state.collapsed = !state.collapsed;
                } else if resp.clicked() {
                    state.active = i;
                    state.collapsed = false;
                }
                x = r.max.x + 4.0;
            }
            // bouton replier / déplier
            let cr = Rect::from_center_size(bar.right_center() - vec2(14.0, 0.0), Vec2::splat(20.0));
            let resp = ui.interact(cr, Id::unique("ruban-replier"), Sense::click()).on_hover_text(if state.collapsed {
                "Déplier le ruban"
            } else {
                "Replier le ruban"
            });
            if resp.hovered() {
                ui.painter().rect_filled(cr, 4, ui.visuals().widgets.hovered.weak_bg_fill);
            }
            let col = ui.visuals().text_color();
            let c = cr.center();
            let d = if state.collapsed { 1.0 } else { -1.0 };
            ui.painter().line_segment([c + vec2(-5.0, -2.5 * d), c + vec2(0.0, 2.5 * d)], Stroke::new(1.4, col));
            ui.painter().line_segment([c + vec2(5.0, -2.5 * d), c + vec2(0.0, 2.5 * d)], Stroke::new(1.4, col));
            if resp.clicked() {
                state.collapsed = !state.collapsed;
            }
            // --- corps
            if !state.collapsed {
                let tab = &tabs[state.active];
                let (body, _) = ui.allocate_exact_size(vec2(full_w, BODY_H), Sense::hover());
                ui.painter().rect_filled(body, 6, ui.visuals().faint_bg_color);
                // onglet trop large pour la fenêtre : une flèche de chaque côté
                // (largeur du contenu et position mesurées à l'image précédente)
                let inner = body.shrink2(vec2(4.0, 3.0));
                let mem = Id::unique(("ruban-defilement", state.active));
                let (content_w, offset) = ui.data(|d| d.get_temp::<(f32, f32)>(mem)).unwrap_or((0.0, 0.0));
                let overflow = content_w > inner.width() + 1.0;
                let view = if overflow { inner.shrink2(vec2(ARROW_W + 2.0, 0.0)) } else { inner };
                let mut target = None;
                if overflow {
                    let size = vec2(ARROW_W, inner.height());
                    if scroll_arrow(ui, Rect::from_min_size(inner.min, size), -1.0, offset > 0.5) {
                        target = Some(scrolled(offset, -1.0, view.width(), content_w));
                    }
                    let right = Rect::from_min_size(pos2(inner.max.x - ARROW_W, inner.min.y), size);
                    if scroll_arrow(ui, right, 1.0, offset < content_w - view.width() - 0.5) {
                        target = Some(scrolled(offset, 1.0, view.width(), content_w));
                    }
                }
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(view).layout(egui::Layout::left_to_right(egui::Align::Min)));
                // la molette fait aussi défiler le ruban
                child.style_mut().always_scroll_the_only_direction = true;
                let mut area = egui::ScrollArea::horizontal();
                if let Some(t) = target {
                    area = area.horizontal_scroll_offset(t);
                }
                let shown = area
                    .id_salt(("ruban-corps", state.active))
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(&mut child, |ui| {
                        ui.horizontal_top(|ui| {
                            ui.set_min_height(BODY_H - 6.0);
                            for (gi, g) in tab.groups.iter().enumerate() {
                                if gi > 0 {
                                    let x = ui.cursor().min.x + 3.0;
                                    let y0 = ui.cursor().min.y + 4.0;
                                    ui.painter().vline(
                                        x,
                                        y0..=y0 + BODY_H - 16.0,
                                        Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color),
                                    );
                                    ui.add_space(8.0);
                                }
                                let r = group_ui(ui, state, g);
                                if out.is_none() {
                                    out = r;
                                }
                            }
                        });
                    });
                let now = (shown.content_size.x, shown.state.clamped_offset().x);
                if now != (content_w, offset) {
                    ui.data_mut(|d| d.insert_temp(mem, now));
                    ui.ctx().request_repaint();
                }
            }
        });
    });
    out
}

/// Barre d'accès rapide (au-dessus du ruban) : boutons d'icônes ou boutons texte à menu.
pub fn quick_bar(ui: &mut Ui, state: &mut RibbonState, items: &[RibbonButton]) -> Option<String> {
    let mut out = None;
    for b in items {
        if b.separator {
            ui.separator();
            continue;
        }
        let text_w = if b.label.is_empty() || !b.icon.is_empty() && b.menu.is_empty() {
            0.0
        } else {
            ui.fonts_mut(|f| f.layout_no_wrap(b.label.clone(), FontId::proportional(13.0), Color32::WHITE).size().x) + 12.0
        };
        let icon_w = if b.icon.is_empty() { 0.0 } else { 24.0 };
        let (rect, resp) = ui.allocate_exact_size(vec2(icon_w + text_w + 4.0, 24.0), if b.enabled { Sense::click() } else { Sense::hover() });
        let open = state.open_menu.as_deref() == Some(b.id.as_str());
        button_bg(ui, rect, &resp, b, open);
        if !b.icon.is_empty() {
            paint_icon(ui.painter(), Rect::from_min_size(rect.min + vec2(4.0, 4.0), Vec2::splat(16.0)), &b.icon, &style(ui, b.enabled));
        }
        if text_w > 0.0 {
            ui.painter().text(
                pos2(rect.min.x + icon_w + 6.0, rect.center().y),
                Align2::LEFT_CENTER,
                &b.label,
                FontId::proportional(13.0),
                text_color(ui, b.enabled),
            );
        }
        let resp = if b.tooltip.is_empty() && !b.label.is_empty() && text_w == 0.0 { resp.on_hover_text(&b.label) } else { hover_tip(resp, b) };
        if resp.clicked() {
            if b.menu.is_empty() {
                out = Some(b.id.clone());
            } else {
                toggle_menu(state, &b.id);
            }
        }
        out = out.or_else(|| dropdown(ui, state, &b.id, rect, &b.menu));
    }
    out
}

// ---------------------------------------------------------------------- ruban décrit en texte

/// Construit des onglets à partir d'une description texte, une ligne par groupe :
///
/// ```text
/// Accueil | Presse-papiers | +Coller(paste) ; Couper(cut) ; Copier(copy)
/// Accueil | Exécuter | +Départ(play) ; +Stop(stop)
/// ```
///
/// `+` devant un libellé = grand bouton ; `(icône)` facultatif ; les petits boutons consécutifs
/// sont empilés par trois. L'identifiant renvoyé est « Onglet/Groupe/Libellé ».
pub fn tabs_from_spec(spec: &str) -> Vec<RibbonTab> {
    let mut tabs: Vec<RibbonTab> = Vec::new();
    for line in spec.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let parts: Vec<&str> = line.splitn(3, '|').map(str::trim).collect();
        if parts.len() < 3 {
            continue;
        }
        let (tab, group) = (parts[0], parts[1]);
        let mut g = RibbonGroup::new(group);
        let mut pending: Vec<RibbonButton> = Vec::new();
        for item in parts[2].split(';').map(str::trim).filter(|s| !s.is_empty()) {
            let large = item.starts_with('+');
            let item = item.trim_start_matches('+').trim();
            let (label, icon) = match (item.find('('), item.ends_with(')')) {
                (Some(i), true) => (item[..i].trim(), &item[i + 1..item.len() - 1]),
                _ => (item, ""),
            };
            let b = RibbonButton::new(format!("{tab}/{group}/{label}"), label, icon);
            if large {
                if !pending.is_empty() {
                    g = g.small(std::mem::take(&mut pending));
                }
                g = g.large(b);
            } else {
                pending.push(b);
            }
        }
        if !pending.is_empty() {
            g = g.small(pending);
        }
        match tabs.iter_mut().find(|t| t.title == tab) {
            Some(t) => t.groups.push(g),
            None => tabs.push(RibbonTab::new(tab).group(g)),
        }
    }
    tabs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defilement_borne() {
        assert_eq!(scrolled(0.0, 1.0, 500.0, 2000.0), 400.0);
        assert_eq!(scrolled(1400.0, 1.0, 500.0, 2000.0), 1500.0);
        assert_eq!(scrolled(100.0, -1.0, 500.0, 2000.0), 0.0);
        assert_eq!(scrolled(0.0, 1.0, 500.0, 300.0), 0.0);
    }

    #[test]
    fn spec() {
        let t = tabs_from_spec(
            "Accueil | Presse-papiers | +Coller(paste) ; Couper(cut) ; Copier(copy) ; Dupliquer\nAccueil | Exécuter | +Départ(play)\nFiche | Grille | Grille(grid)",
        );
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].groups.len(), 2);
        let g = &t[0].groups[0];
        assert!(matches!(&g.items[0], RibbonItem::Large(b) if b.id == "Accueil/Presse-papiers/Coller" && b.icon == "paste"));
        assert_eq!(g.items.len(), 2);
        assert!(matches!(&g.items[1], RibbonItem::Stack(l) if l.len() == 3 && l[2].icon.is_empty()));
    }
}
