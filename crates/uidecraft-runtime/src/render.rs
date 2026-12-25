//! Rendu egui d'une fiche. Le même code sert au concepteur (mode conception)
//! et à l'application générée (mode exécution) : ce qu'on voit est ce qu'on obtient.

use crate::model::{Align, Component, Path, Value};
use crate::registry::Registry;
use eframe::egui::{self, Color32, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use std::collections::HashMap;

pub(crate) mod editors;
pub(crate) mod extra;

/// Événement émis par un composant à l'exécution.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// Nom du composant (ou de la fiche).
    pub component: String,
    /// Nom de l'événement, ex. `OnClick`.
    pub event: String,
    /// Argument texte (voir la colonne « argument » de l'inspecteur).
    pub arg: String,
}

/// Rendu personnalisé d'un type de composant (plugins, Canvas2D enrichi, ...).
/// Renvoie éventuellement un événement `(nom, argument)`.
pub type CustomRenderer = Box<dyn Fn(&mut Ui, Rect, &mut Component) -> Option<(String, String)>>;

/// Position calculée d'un composant (utilisée par le concepteur pour la sélection).
#[derive(Clone, Debug)]
pub struct Placed {
    pub path: Path,
    pub rect: Rect,
    /// Zone cliente pour les conteneurs (où l'on dépose des enfants).
    pub client: Option<Rect>,
    pub align: Align,
    pub container: bool,
}

pub struct Renderer<'a> {
    /// Mode conception : pas d'événements, composants invisibles affichés estompés.
    pub design: bool,
    pub events: Vec<Event>,
    pub placed: Vec<Placed>,
    pub registry: Option<&'a Registry>,
    pub custom: Option<&'a HashMap<String, CustomRenderer>>,
    /// Radios cochés pendant ce rendu : (nom, groupe), pour décocher les autres.
    pub radio_checked: Vec<(String, String)>,
    /// Composant le plus en avant sous la souris ayant un PopupMenu : (menu, composant).
    pub popup_target: Option<(String, String)>,
    /// Splitter glissé pendant ce rendu : (nom, déplacement en points, glissé terminé).
    pub split_drag: Option<(String, f32, bool)>,
}

impl<'a> Renderer<'a> {
    pub fn new(design: bool) -> Self {
        Self {
            design,
            events: Vec::new(),
            placed: Vec::new(),
            registry: None,
            custom: None,
            radio_checked: Vec::new(),
            popup_target: None,
            split_drag: None,
        }
    }

    fn emit(&mut self, c: &Component, event: &str, arg: impl Into<String>) {
        if !self.design {
            self.events.push(Event { component: c.name.clone(), event: event.into(), arg: arg.into() });
        }
    }

    fn is_container(&self, c: &Component) -> bool {
        match c.kind.as_str() {
            "Panel" | "GroupBox" | "ScrollBox" | "PageControl" | "TabSheet" => true,
            k => self.registry.and_then(|r| r.get(k)).map(|d| d.container).unwrap_or(!c.children.is_empty()),
        }
    }
}

fn rgba(c: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

/// Calcule la place de chaque enfant dans `client`, comme la VCL :
/// d'abord les alTop, puis alBottom, alLeft, alRight, alClient ; les alNone sont
/// positionnés par rapport à l'origine de la zone cliente.
pub fn layout(list: &[Component], client: Rect, design: bool) -> Vec<Option<Rect>> {
    let mut out: Vec<Option<Rect>> = vec![None; list.len()];
    let mut rem = client;
    let shown = |c: &Component| design || c.bool("Visible", true);
    for pass in [Align::Top, Align::Bottom, Align::Left, Align::Right, Align::Client] {
        for (i, c) in list.iter().enumerate() {
            if c.align != pass || !shown(c) {
                continue;
            }
            let r = match pass {
                Align::Top => {
                    let h = c.height.clamp(0.0, rem.height().max(0.0));
                    let r = Rect::from_min_size(rem.min, vec2(rem.width(), h));
                    rem.min.y += h;
                    r
                }
                Align::Bottom => {
                    let h = c.height.clamp(0.0, rem.height().max(0.0));
                    let r = Rect::from_min_max(pos2(rem.min.x, rem.max.y - h), rem.max);
                    rem.max.y -= h;
                    r
                }
                Align::Left => {
                    let w = c.width.clamp(0.0, rem.width().max(0.0));
                    let r = Rect::from_min_size(rem.min, vec2(w, rem.height()));
                    rem.min.x += w;
                    r
                }
                Align::Right => {
                    let w = c.width.clamp(0.0, rem.width().max(0.0));
                    let r = Rect::from_min_max(pos2(rem.max.x - w, rem.min.y), rem.max);
                    rem.max.x -= w;
                    r
                }
                _ => rem,
            };
            out[i] = Some(r);
        }
    }
    for (i, c) in list.iter().enumerate() {
        if c.align == Align::None && shown(c) {
            out[i] = Some(Rect::from_min_size(client.min + vec2(c.left, c.top), vec2(c.width.max(1.0), c.height.max(1.0))));
        }
    }
    out
}

/// Zone cliente d'un conteneur (où se placent ses enfants).
pub fn client_rect(c: &Component, rect: Rect) -> Rect {
    match c.kind.as_str() {
        "Panel" => rect.shrink(c.f64("Padding", 4.0) as f32),
        "GroupBox" => Rect::from_min_max(rect.min + vec2(6.0, 20.0), rect.max - vec2(6.0, 6.0)),
        "ScrollBox" => rect.shrink(2.0),
        "PageControl" => Rect::from_min_max(rect.min + vec2(2.0, 28.0), rect.max - vec2(2.0, 2.0)),
        "TabSheet" => rect,
        "Expander" => Rect::from_min_max(rect.min + vec2(4.0, extra::EXPANDER_HEAD + 2.0), rect.max - vec2(4.0, 4.0)),
        _ => rect.shrink(4.0),
    }
}

/// Dessine une liste de composants dans `client`.
pub fn render_list(ui: &mut Ui, list: &mut [Component], client: Rect, path: &mut Path, r: &mut Renderer) {
    let rects = layout(list, client, r.design);
    for (i, c) in list.iter_mut().enumerate() {
        if let Some(rect) = rects[i] {
            path.push(i);
            render_component(ui, c, rect, path, r);
            path.pop();
        }
    }
    apply_splitter(list, r);
}

/// Splitter (TSplitter) : redimensionne le composant aligné du même côté placé juste avant lui.
fn apply_splitter(list: &mut [Component], r: &mut Renderer) {
    let Some((name, delta, done)) = r.split_drag.clone() else { return };
    let Some(si) = list.iter().position(|c| c.name == name && c.kind == "Splitter") else { return };
    let align = list[si].align;
    let min = list[si].f64("MinSize", 30.0) as f32;
    let Some(ti) = (0..si).rev().find(|&j| list[j].align == align && list[j].bool("Visible", true)) else {
        r.split_drag = None;
        return;
    };
    let t = &mut list[ti];
    let size = match align {
        Align::Left => {
            t.width = (t.width + delta).max(min);
            t.width
        }
        Align::Right => {
            t.width = (t.width - delta).max(min);
            t.width
        }
        Align::Top => {
            t.height = (t.height + delta).max(min);
            t.height
        }
        Align::Bottom => {
            t.height = (t.height - delta).max(min);
            t.height
        }
        _ => return,
    };
    let target = t.name.clone();
    r.split_drag = None;
    // OnMoved au relâchement, comme la VCL
    if !r.design && done {
        r.events.push(Event { component: name, event: "OnMoved".into(), arg: format!("{target};{size:.0}") });
    }
}

fn child_ui(ui: &mut Ui, c: &Component, rect: Rect, layout: Layout) -> Ui {
    let mut cui = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout).id_salt(("uidecraft", c.name.as_str())));
    cui.set_clip_rect(rect.intersect(ui.clip_rect()));
    cui
}

fn render_component(ui: &mut Ui, c: &mut Component, rect: Rect, path: &mut Path, r: &mut Renderer) {
    let container = r.is_container(c);
    let client = container.then(|| client_rect(c, rect));
    r.placed.push(Placed { path: path.clone(), rect, client, align: c.align, container });
    // clic droit : le dernier composant dessiné sous la souris (le plus en avant) l'emporte
    let popup = c.text("PopupMenu");
    if !r.design && !popup.is_empty() && ui.rect_contains_pointer(rect) {
        r.popup_target = Some((popup, c.name.clone()));
    }

    let mut cui = child_ui(ui, c, rect, Layout::left_to_right(egui::Align::Center));
    if r.design && !c.bool("Visible", true) {
        cui.multiply_opacity(0.35);
    }
    if !r.design && !c.bool("Enabled", true) {
        cui.disable();
    }
    let ui = &mut cui;

    // Rendu personnalisé (prioritaire, y compris pour remplacer un composant intégré).
    if let Some(f) = r.custom.and_then(|m| m.get(&c.kind)) {
        if let Some((ev, arg)) = f(ui, rect, c) {
            r.emit(c, &ev, arg);
        }
        hint(ui, c, rect, r);
        return;
    }

    if extra::render(ui, c, rect, path, r) {
        hint(ui, c, rect, r);
        return;
    }

    let name = c.name.clone();
    match c.kind.as_str() {
        "Label" => {
            let mut rt = RichText::new(c.text("Caption")).size(c.f64("FontSize", 14.0) as f32);
            if c.bool("Bold", false) {
                rt = rt.strong();
            }
            if let Some(col) = c.color("Color").filter(|x| x[3] > 0) {
                rt = rt.color(rgba(col));
            }
            let resp = ui.add(egui::Label::new(rt).sense(Sense::click()).truncate());
            if resp.clicked() {
                r.emit(c, "OnClick", "");
            }
        }
        "Button" => {
            if ui.put(rect, egui::Button::new(c.text("Caption"))).clicked() {
                r.emit(c, "OnClick", "");
            }
        }
        "Edit" => {
            let mut s = c.text("Text");
            let hint_text = c.text("TextHint");
            let resp = ui.put(
                rect,
                egui::TextEdit::singleline(&mut s).hint_text(hint_text).password(c.bool("Password", false)).align(egui::Align2::LEFT_CENTER),
            );
            if resp.changed() {
                c.set("Text", Value::Text(s.clone()));
                r.emit(c, "OnChange", s.clone());
            }
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                r.emit(c, "OnEnter", s);
            }
        }
        "Memo" => {
            let mut s = c.text("Text");
            let mut te = egui::TextEdit::multiline(&mut s).interactive(!c.bool("ReadOnly", false)).desired_width(f32::INFINITY);
            if c.bool("Monospace", false) {
                te = te.font(egui::TextStyle::Monospace);
            }
            let mut changed = false;
            let mut sub = child_ui(ui, c, rect, Layout::top_down(egui::Align::Min));
            egui::ScrollArea::vertical().id_salt(("memo", name.as_str())).auto_shrink(false).show(&mut sub, |ui| {
                let h = ui.available_height();
                changed = ui.add_sized(vec2(ui.available_width(), h), te).changed();
            });
            if changed {
                c.set("Text", Value::Text(s.clone()));
                r.emit(c, "OnChange", s);
            }
        }
        "CheckBox" => {
            let mut b = c.bool("Checked", false);
            if ui.checkbox(&mut b, c.text("Caption")).changed() {
                c.set("Checked", Value::Bool(b));
                r.emit(c, "OnChange", b.to_string());
            }
        }
        "RadioButton" => {
            let checked = c.bool("Checked", false);
            if ui.radio(checked, c.text("Caption")).clicked() && !checked {
                c.set("Checked", Value::Bool(true));
                r.radio_checked.push((name.clone(), c.text("Group")));
                r.emit(c, "OnChange", "true");
            }
        }
        "ComboBox" => {
            let items: Vec<String> = c.text("Items").lines().map(str::to_owned).collect();
            let mut idx = c.i64("ItemIndex", 0);
            let selected = usize::try_from(idx).ok().and_then(|i| items.get(i)).cloned().unwrap_or_default();
            let before = idx;
            egui::ComboBox::from_id_salt(("combo", name.as_str())).selected_text(selected).width(rect.width() - 8.0).show_ui(ui, |ui| {
                for (i, it) in items.iter().enumerate() {
                    ui.selectable_value(&mut idx, i as i64, it);
                }
            });
            if idx != before {
                c.set("ItemIndex", Value::Int(idx));
                let txt = usize::try_from(idx).ok().and_then(|i| items.get(i)).cloned().unwrap_or_default();
                r.emit(c, "OnChange", txt);
            }
        }
        "ListBox" => {
            let items: Vec<String> = c.text("Items").lines().map(str::to_owned).collect();
            let idx = c.i64("ItemIndex", -1);
            let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
            ui.painter().rect_filled(rect, 2, ui.visuals().extreme_bg_color);
            ui.painter().rect_stroke(rect, 2, stroke, StrokeKind::Inside);
            let mut sub = child_ui(ui, c, rect.shrink(2.0), Layout::top_down_justified(egui::Align::Min));
            let mut new_idx = None;
            let mut dbl = None;
            egui::ScrollArea::vertical().id_salt(("list", name.as_str())).auto_shrink(false).show(&mut sub, |ui| {
                for (i, it) in items.iter().enumerate() {
                    let resp = ui.selectable_label(idx == i as i64, it);
                    if resp.clicked() {
                        new_idx = Some(i);
                    }
                    if resp.double_clicked() {
                        dbl = Some(it.clone());
                    }
                }
            });
            if let Some(i) = new_idx.filter(|i| *i as i64 != idx) {
                c.set("ItemIndex", Value::Int(i as i64));
                r.emit(c, "OnChange", items[i].clone());
            }
            if let Some(it) = dbl {
                r.emit(c, "OnDblClick", it);
            }
        }
        "TrackBar" => {
            let (min, max) = (c.f64("Min", 0.0), c.f64("Max", 100.0));
            let mut v = c.f64("Position", 50.0);
            let dec = c.i64("Decimals", 0).clamp(0, 6) as usize;
            ui.spacing_mut().slider_width = (rect.width() - 64.0).max(20.0);
            let resp = ui.add(egui::Slider::new(&mut v, min..=max.max(min)).fixed_decimals(dec).suffix(c.text("Suffix")));
            if resp.changed() {
                c.set("Position", Value::Float(v));
                r.emit(c, "OnChange", format!("{v:.dec$}"));
            }
        }
        "SpinEdit" => {
            let (min, max) = (c.f64("Min", -1000.0), c.f64("Max", 1000.0));
            let mut v = c.f64("Value", 0.0);
            let dec = c.i64("Decimals", 0).clamp(0, 6) as usize;
            let resp = ui.put(
                rect,
                egui::DragValue::new(&mut v)
                    .range(min..=max.max(min))
                    .speed(c.f64("Increment", 1.0) * 0.2)
                    .fixed_decimals(dec)
                    .suffix(c.text("Suffix")),
            );
            if resp.changed() {
                c.set("Value", Value::Float(v));
                r.emit(c, "OnChange", format!("{v:.dec$}"));
            }
        }
        "ProgressBar" => {
            let p = c.f64("Position", 0.0).clamp(0.0, 1.0) as f32;
            let mut pb = egui::ProgressBar::new(p).desired_width(rect.width()).desired_height(rect.height());
            if c.bool("ShowText", true) {
                pb = pb.show_percentage();
            }
            ui.put(rect, pb);
        }
        "Image" => {
            let path = c.text("Path");
            let resp = if path.trim().is_empty() {
                placeholder(ui, rect, "🖼 Image", Color32::from_rgb(90, 80, 120));
                ui.interact(rect, ui.scope_id().with(("img", name.as_str())), Sense::click())
            } else {
                let uri = if path.contains("://") { path } else { format!("file://{}", path.replace('\\', "/")) };
                ui.put(rect, egui::Image::new(uri).fit_to_exact_size(rect.size()).sense(Sense::click()))
            };
            if resp.clicked() {
                r.emit(c, "OnClick", "");
            }
        }
        "Hyperlink" => {
            ui.hyperlink_to(c.text("Caption"), c.text("Url"));
        }
        "Separator" => {
            let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
            if c.bool("Vertical", false) {
                ui.painter().vline(rect.center().x, rect.y_range(), stroke);
            } else {
                ui.painter().hline(rect.x_range(), rect.center().y, stroke);
            }
        }

        // ---------- conteneurs ----------
        "Panel" => {
            let fill = c.color("Color").filter(|x| x[3] > 0).map(rgba).unwrap_or_else(|| ui.visuals().faint_bg_color);
            ui.painter().rect_filled(rect, 2, fill);
            if c.bool("Border", true) {
                let s = ui.visuals().widgets.noninteractive.bg_stroke;
                ui.painter().rect_stroke(rect, 2, s, StrokeKind::Inside);
            }
            render_children(ui, c, rect, path, r);
        }
        "GroupBox" => {
            let s = ui.visuals().widgets.noninteractive.bg_stroke;
            let frame = Rect::from_min_max(rect.min + vec2(0.0, 8.0), rect.max);
            ui.painter().rect_stroke(frame, 4, s, StrokeKind::Inside);
            let galley = ui.painter().layout_no_wrap(c.text("Caption"), FontId::proportional(13.0), ui.visuals().text_color());
            let tpos = rect.min + vec2(10.0, 0.0);
            let bg = Rect::from_min_size(tpos - vec2(4.0, 0.0), galley.size() + vec2(8.0, 0.0));
            ui.painter().rect_filled(bg, 0, ui.visuals().panel_fill);
            ui.painter().galley(tpos, galley, ui.visuals().text_color());
            render_children(ui, c, rect, path, r);
        }
        "ScrollBox" => {
            let s = ui.visuals().widgets.noninteractive.bg_stroke;
            ui.painter().rect_stroke(rect, 2, s, StrokeKind::Inside);
            if r.design {
                render_children(ui, c, rect, path, r);
            } else {
                let size = vec2(c.f64("ContentWidth", 400.0) as f32, c.f64("ContentHeight", 400.0) as f32);
                let mut sub = child_ui(ui, c, client_rect(c, rect), Layout::top_down(egui::Align::Min));
                egui::ScrollArea::both().id_salt(("scroll", name.as_str())).auto_shrink(false).show(&mut sub, |ui| {
                    let (content, _) = ui.allocate_exact_size(size, Sense::hover());
                    render_list(ui, &mut c.children, content, path, r);
                });
            }
        }
        "PageControl" => {
            let s = ui.visuals().widgets.noninteractive.bg_stroke;
            let body = Rect::from_min_max(rect.min + vec2(0.0, 26.0), rect.max);
            ui.painter().rect_stroke(body, 2, s, StrokeKind::Inside);
            let n = c.children.len();
            let mut active = c.i64("ActivePage", 0).clamp(0, n.saturating_sub(1) as i64) as usize;
            let mut switched = None;
            for (i, tab) in tab_rects(ui, c, rect).into_iter().enumerate() {
                let title = tab_title(&c.children[i]);
                let galley = ui.painter().layout_no_wrap(title, FontId::proportional(13.0), ui.visuals().text_color());
                let resp = ui.interact(tab, ui.scope_id().with(("tab", name.as_str(), i)), Sense::click());
                let fill = if i == active {
                    ui.visuals().selection.bg_fill.gamma_multiply(0.6)
                } else if resp.hovered() {
                    ui.visuals().widgets.hovered.weak_bg_fill
                } else {
                    ui.visuals().widgets.inactive.weak_bg_fill
                };
                ui.painter().rect_filled(tab, CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, fill);
                ui.painter().galley(tab.min + vec2(10.0, 5.0), galley, ui.visuals().text_color());
                if resp.clicked() && i != active && !r.design {
                    switched = Some(i);
                }
            }
            if let Some(i) = switched {
                active = i;
                c.set("ActivePage", Value::Int(i as i64));
                r.emit(c, "OnChange", i.to_string());
            }
            let content = client_rect(c, rect);
            if let Some(sheet) = c.children.get_mut(active) {
                path.push(active);
                render_component(ui, sheet, content, path, r);
                path.pop();
            }
        }
        "TabSheet" => {
            render_children(ui, c, rect, path, r);
        }
        "MainMenu" => {
            ui.painter().rect_filled(rect, 0, ui.visuals().panel_fill);
            let spec = c.text("Items");
            let mut clicked: Option<String> = None;
            let mut sub = child_ui(ui, c, rect, Layout::left_to_right(egui::Align::Center));
            egui::MenuBar::new().ui(&mut sub, |ui| {
                for line in spec.lines() {
                    let (title, items) = line.split_once('|').unwrap_or((line, ""));
                    ui.menu_button(title.trim(), |ui| {
                        for it in items.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                            if it == "-" {
                                ui.separator();
                            } else if ui.button(it).clicked() {
                                clicked = Some(format!("{}/{}", title.trim(), it));
                            }
                        }
                    });
                }
            });
            if let Some(it) = clicked {
                r.emit(c, "OnItemClick", it);
            }
        }
        "ToolBar" => {
            ui.painter().rect_filled(rect, 0, ui.visuals().faint_bg_color);
            ui.add_space(4.0);
            let mut clicked = None;
            for b in c.text("Buttons").split(';').map(str::trim).filter(|s| !s.is_empty()) {
                if b == "|" {
                    ui.separator();
                } else if ui.button(b).clicked() {
                    clicked = Some(b.to_owned());
                }
            }
            if let Some(b) = clicked {
                r.emit(c, "OnButtonClick", b);
            }
        }
        "StatusBar" => {
            ui.painter().rect_filled(rect, 0, ui.visuals().faint_bg_color);
            ui.painter().hline(rect.x_range(), rect.min.y, ui.visuals().widgets.noninteractive.bg_stroke);
            ui.add_space(6.0);
            for (i, p) in c.text("Panels").split(';').enumerate() {
                if i > 0 {
                    ui.separator();
                }
                ui.label(RichText::new(p).size(12.0));
            }
        }

        // ---------- MakerCraft ----------
        "Canvas2D" => canvas2d(ui, c, rect, r),
        "DRO" => dro(ui, c, rect, r),
        "JogPad" => jogpad(ui, c, rect, r),
        "GCodeConsole" => console(ui, c, rect, r),

        // ---------- composants perso (plugins) ou inconnus ----------
        _ => {
            let col = r.registry.and_then(|reg| reg.get(&c.kind)).and_then(|d| d.color).map(rgba).unwrap_or(Color32::from_rgb(110, 80, 170));
            placeholder(ui, rect, &format!("{}\n{}", c.kind, c.name), col);
            if container {
                render_children(ui, c, rect, path, r);
            } else if ui.interact(rect, ui.scope_id().with(("custom", name.as_str())), Sense::click()).clicked() {
                r.emit(c, "OnClick", "");
            }
        }
    }
    hint(ui, c, rect, r);
}

fn tab_title(sheet: &Component) -> String {
    if sheet.kind == "TabSheet" { sheet.text("Caption") } else { sheet.name.clone() }
}

/// Rectangles des onglets d'un PageControl (partagé avec le concepteur).
pub fn tab_rects(ui: &Ui, c: &Component, rect: Rect) -> Vec<Rect> {
    let mut x = rect.min.x + 2.0;
    c.children
        .iter()
        .map(|sheet| {
            let w = ui.fonts_mut(|f| f.layout_no_wrap(tab_title(sheet), FontId::proportional(13.0), Color32::WHITE).size().x) + 20.0;
            let r = Rect::from_min_size(pos2(x, rect.min.y + 2.0), vec2(w, 24.0));
            x += w + 2.0;
            r
        })
        .collect()
}

fn render_children(ui: &mut Ui, c: &mut Component, rect: Rect, path: &mut Path, r: &mut Renderer) {
    let client = client_rect(c, rect);
    let mut sub = child_ui(ui, c, client, Layout::top_down(egui::Align::Min));
    render_list(&mut sub, &mut c.children, client, path, r);
}

fn hint(ui: &mut Ui, c: &Component, rect: Rect, r: &Renderer) {
    let h = c.text("Hint");
    if !r.design && !h.is_empty() {
        ui.interact(rect, ui.scope_id().with(("hint", c.name.as_str())), Sense::hover()).on_hover_text(h);
    }
}

fn placeholder(ui: &mut Ui, rect: Rect, text: &str, col: Color32) {
    ui.painter().rect_filled(rect, 4, col.gamma_multiply(0.25));
    ui.painter().rect_stroke(rect, 4, Stroke::new(1.5, col), StrokeKind::Inside);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, FontId::proportional(12.0), ui.visuals().text_color());
}

// ------------------------------------------------------------------ MakerCraft

fn canvas2d(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let bg = c.color("Background").map(rgba).unwrap_or(Color32::from_rgb(24, 22, 34));
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 2, bg);
    let zoom = c.f64("Zoom", 2.0).max(0.05) as f32;
    let step = (c.f64("GridStep", 10.0) as f32 * zoom).max(4.0);
    let origin = pos2(rect.min.x + 24.0, rect.max.y - 24.0);
    let grid = Stroke::new(1.0, Color32::from_white_alpha(18));
    let mut x = origin.x;
    while x < rect.max.x {
        p.vline(x, rect.y_range(), grid);
        x += step;
    }
    let mut y = origin.y;
    while y > rect.min.y {
        p.hline(rect.x_range(), y, grid);
        y -= step;
    }
    if c.bool("ShowAxes", true) {
        p.line_segment([pos2(origin.x, origin.y), pos2(rect.max.x, origin.y)], Stroke::new(1.5, Color32::from_rgb(220, 70, 70)));
        p.line_segment([pos2(origin.x, origin.y), pos2(origin.x, rect.min.y)], Stroke::new(1.5, Color32::from_rgb(70, 200, 90)));
        p.text(
            pos2(rect.max.x - 10.0, origin.y - 10.0),
            egui::Align2::CENTER_CENTER,
            "X",
            FontId::proportional(11.0),
            Color32::from_rgb(220, 70, 70),
        );
        p.text(
            pos2(origin.x + 10.0, rect.min.y + 10.0),
            egui::Align2::CENTER_CENTER,
            "Y",
            FontId::proportional(11.0),
            Color32::from_rgb(70, 200, 90),
        );
    }
    let resp = ui.interact(rect, ui.scope_id().with(("canvas", c.name.as_str())), Sense::click());
    let to_mm = |pos: Pos2| ((pos.x - origin.x) / zoom, (origin.y - pos.y) / zoom);
    if let Some(pos) = resp.hover_pos() {
        let (mx, my) = to_mm(pos);
        p.text(
            rect.right_top() + vec2(-6.0, 6.0),
            egui::Align2::RIGHT_TOP,
            format!("X {mx:.2}  Y {my:.2}"),
            FontId::monospace(11.0),
            Color32::from_gray(200),
        );
        if ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
            r.emit(c, "OnMouseMove", format!("{mx:.3};{my:.3}"));
        }
    }
    if resp.clicked()
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let (mx, my) = to_mm(pos);
        r.emit(c, "OnClick", format!("{mx:.3};{my:.3}"));
    }
}

fn dro(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let axes: Vec<String> = c.text("Axes").split(';').map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).collect();
    let mut values: Vec<f64> = c.text("Values").split(';').map(|s| s.trim().replace(',', ".").parse().unwrap_or(0.0)).collect();
    values.resize(axes.len(), 0.0);
    let dec = c.i64("Decimals", 3).clamp(0, 6) as usize;
    let units = c.text("Units");
    ui.painter().rect_filled(rect, 4, Color32::from_rgb(16, 14, 24));
    let n = axes.len().max(1) as f32;
    let row_h = rect.height() / n;
    let font = FontId::monospace((row_h * 0.55).clamp(10.0, 28.0));
    let colors = [Color32::from_rgb(230, 90, 90), Color32::from_rgb(90, 210, 110), Color32::from_rgb(90, 150, 240), Color32::from_rgb(220, 180, 70)];
    let mut zeroed = None;
    for (i, ax) in axes.iter().enumerate() {
        let row = Rect::from_min_size(rect.min + vec2(0.0, i as f32 * row_h), vec2(rect.width(), row_h));
        let col = colors[i % colors.len()];
        let p = ui.painter();
        p.text(row.left_center() + vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, ax, font.clone(), col);
        p.text(
            row.right_center() - vec2(34.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            format!("{:.dec$} {units}", values[i]),
            font.clone(),
            Color32::from_rgb(170, 255, 190),
        );
        let b = Rect::from_center_size(row.right_center() - vec2(16.0, 0.0), vec2(22.0, (row_h - 6.0).clamp(12.0, 22.0)));
        if ui.put(b, egui::Button::new(RichText::new("0").small())).clicked() {
            zeroed = Some(i);
        }
    }
    if let Some(i) = zeroed {
        values[i] = 0.0;
        let s: Vec<String> = values.iter().map(|v| format!("{v}")).collect();
        c.set("Values", Value::Text(s.join(";")));
        r.emit(c, "OnZero", axes[i].clone());
    }
}

fn jogpad(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let steps: Vec<String> = c.text("Steps").split(';').map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).collect();
    let mut idx = c.i64("StepIndex", 0).clamp(0, steps.len().saturating_sub(1) as i64) as usize;
    let show_z = c.bool("ShowZ", true);
    let step_h = 24.0;
    let pad = Rect::from_min_max(rect.min, pos2(rect.max.x - if show_z { 50.0 } else { 0.0 }, rect.max.y - step_h - 4.0));
    let cw = pad.width() / 3.0;
    let ch = pad.height() / 3.0;
    let cell = |col: f32, row: f32| Rect::from_min_size(pad.min + vec2(col * cw, row * ch), vec2(cw, ch)).shrink(2.0);
    let step = steps.get(idx).cloned().unwrap_or_else(|| "1".into());
    let mut jog: Option<&str> = None;
    for (label, col, row, code) in [("▲ Y+", 1.0, 0.0, "Y+"), ("< X-", 0.0, 1.0, "X-"), ("X+ >", 2.0, 1.0, "X+"), ("▼ Y-", 1.0, 2.0, "Y-")] {
        if ui.put(cell(col, row), egui::Button::new(label)).clicked() {
            jog = Some(code);
        }
    }
    if ui.put(cell(1.0, 1.0), egui::Button::new("⌂")).clicked() {
        r.emit(c, "OnHome", "");
    }
    if show_z {
        let zc = Rect::from_min_max(pos2(pad.max.x + 4.0, pad.min.y), pos2(rect.max.x, pad.max.y));
        let half = zc.height() / 2.0;
        if ui.put(Rect::from_min_size(zc.min, vec2(zc.width(), half)).shrink(2.0), egui::Button::new("Z+")).clicked() {
            jog = Some("Z+");
        }
        if ui.put(Rect::from_min_size(zc.min + vec2(0.0, half), vec2(zc.width(), half)).shrink(2.0), egui::Button::new("Z-")).clicked() {
            jog = Some("Z-");
        }
    }
    if let Some(code) = jog {
        r.emit(c, "OnJog", format!("{code};{step}"));
    }
    let srow = Rect::from_min_max(pos2(rect.min.x, rect.max.y - step_h), rect.max);
    let mut sub = child_ui(ui, c, srow, Layout::left_to_right(egui::Align::Center));
    sub.label("Pas :");
    for (i, s) in steps.iter().enumerate() {
        if sub.selectable_label(i == idx, s).clicked() {
            idx = i;
            c.set("StepIndex", Value::Int(i as i64));
        }
    }
}

fn console(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let entry_h = 26.0;
    let log = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.max.y - entry_h - 4.0));
    ui.painter().rect_filled(log, 2, Color32::from_rgb(14, 12, 20));
    let lines = c.text("Lines");
    let mut sub = child_ui(ui, c, log.shrink(4.0), Layout::top_down(egui::Align::Min));
    egui::ScrollArea::vertical().id_salt(("console", c.name.as_str())).stick_to_bottom(true).auto_shrink(false).show(&mut sub, |ui| {
        for l in lines.lines() {
            let col = if l.starts_with('>') {
                Color32::from_rgb(180, 160, 255)
            } else if l.starts_with("error") || l.starts_with("ALARM") {
                Color32::from_rgb(240, 100, 100)
            } else {
                Color32::from_rgb(170, 255, 190)
            };
            ui.label(RichText::new(l).monospace().color(col));
        }
    });
    let id = ui.scope_id().with(("console-input", c.name.as_str()));
    let mut input: String = ui.data_mut(|d| d.get_temp::<String>(id)).unwrap_or_default();
    let erow = Rect::from_min_max(pos2(rect.min.x, rect.max.y - entry_h), rect.max);
    let edit = Rect::from_min_max(erow.min, pos2(erow.max.x - 74.0, erow.max.y));
    let btn = Rect::from_min_max(pos2(erow.max.x - 70.0, erow.min.y), erow.max);
    let resp = ui.put(
        edit,
        egui::TextEdit::singleline(&mut input).font(egui::TextStyle::Monospace).hint_text("G-code ou $ commande").align(egui::Align2::LEFT_CENTER),
    );
    let send_clicked = ui.put(btn, egui::Button::new("Envoyer")).clicked();
    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if (send_clicked || enter) && !input.trim().is_empty() && !r.design {
        let cmd = input.trim().to_owned();
        let max = c.i64("MaxLines", 500).max(10) as usize;
        let mut all: Vec<String> = lines.lines().map(str::to_owned).collect();
        all.push(format!("> {cmd}"));
        if all.len() > max {
            let cut = all.len() - max;
            all.drain(0..cut);
        }
        c.set("Lines", Value::Text(all.join("\n")));
        r.emit(c, "OnCommand", cmd);
        input.clear();
        resp.request_focus();
    }
    ui.data_mut(|d| d.insert_temp(id, input));
}
