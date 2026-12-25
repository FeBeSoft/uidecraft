//! Composants ajoutés d'après les palettes Delphi / Lazarus et egui-rad-builder :
//! Standard (ToggleButton, RadioGroup, MenuButton, LinkLabel), Supplément (IconButton,
//! SpeedButton, LabeledEdit, ColorButton, DatePicker, Shape, Bevel), Expander,
//! Listes et données (CheckListBox, TreeView, StringGrid, Chart), Système (Timer, Spinner),
//! MakerCraft (Gauge, Knob, Led).

use super::{Renderer, child_ui, render_children, rgba};
use crate::icons::{IconStyle, paint_icon};
use crate::model::{Component, Path, Value};
use eframe::egui::{self, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use std::f32::consts::PI;

fn icon_style(ui: &Ui) -> IconStyle {
    let mut st = IconStyle::default();
    if !ui.visuals().dark_mode {
        st.stroke = Color32::from_rgb(76, 29, 149);
    }
    if !ui.is_enabled() { st.dimmed() } else { st }
}

fn items(c: &Component) -> Vec<String> {
    c.text("Items").lines().map(str::to_owned).collect()
}

fn hex(col: Color32) -> String {
    let [r, g, b, a] = col.to_srgba_unmultiplied();
    format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
}

/// Points d'un arc (angles en radians, 0 = droite, sens trigonométrique écran inversé).
fn arc(center: Pos2, radius: f32, a0: f32, a1: f32) -> Vec<Pos2> {
    let n = ((a1 - a0).abs() * radius / 4.0).clamp(8.0, 96.0) as usize;
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            center + vec2(a.cos(), -a.sin()) * radius
        })
        .collect()
}

/// Rend un composant de cette série. Renvoie `false` si le type n'en fait pas partie.
pub(super) fn render(ui: &mut Ui, c: &mut Component, rect: Rect, path: &mut Path, r: &mut Renderer) -> bool {
    match c.kind.as_str() {
        "ToggleButton" => toggle(ui, c, rect, r),
        "RadioGroup" => radio_group(ui, c, rect, r),
        "MenuButton" => menu_button(ui, c, rect, r),
        "LinkLabel" => {
            if ui.link(c.text("Caption")).clicked() {
                r.emit(c, "OnClick", "");
            }
        }
        "IconButton" => icon_button(ui, c, rect, r),
        "SpeedButton" => speed_button(ui, c, rect, r),
        "LabeledEdit" => labeled_edit(ui, c, rect, r),
        "ColorButton" => color_button(ui, c, rect, r),
        "DatePicker" => date_picker(ui, c, rect, r),
        "Shape" => shape(ui, c, rect, r),
        "Bevel" => bevel(ui, c, rect),
        "Expander" => expander(ui, c, rect, path, r),
        "CheckListBox" => check_list(ui, c, rect, r),
        "TreeView" => tree_view(ui, c, rect, r),
        "StringGrid" => string_grid(ui, c, rect, r),
        "Chart" => chart(ui, c, rect, r),
        "Timer" => timer(ui, c, rect, r),
        "Splitter" => splitter(ui, c, rect, r),
        "PopupMenu" | "OpenDialog" | "SaveDialog" | "SelectDirDialog" | "MessageDialog" => {
            // non visuels : vignette en conception, ouverts par host.execute()
            if r.design {
                nonvisual_tile(ui, rect, &c.kind);
            }
        }
        "CodeEditor" => super::editors::code_editor(ui, c, rect, r),
        "HexView" => super::editors::hex_view(ui, c, rect, r),
        "Spinner" => {
            let s = rect.width().min(rect.height());
            if c.bool("Running", true) {
                ui.put(Rect::from_center_size(rect.center(), Vec2::splat(s)), egui::Spinner::new().size(s));
            } else {
                ui.painter().circle_stroke(rect.center(), s * 0.4, ui.visuals().widgets.noninteractive.fg_stroke);
            }
        }
        "Gauge" => gauge(ui, c, rect),
        "Knob" => knob(ui, c, rect, r),
        "Led" => led(ui, c, rect, r),
        _ => return false,
    }
    true
}

// ------------------------------------------------------------------ Standard

fn toggle(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let down = c.bool("Down", false);
    if ui.put(rect, egui::Button::new(c.text("Caption")).selected(down)).clicked() && !r.design {
        c.set("Down", Value::Bool(!down));
        r.emit(c, "OnChange", (!down).to_string());
    }
}

/// Cadre titré commun au GroupBox et au RadioGroup.
fn titled_frame(ui: &Ui, rect: Rect, title: &str) {
    let s = ui.visuals().widgets.noninteractive.bg_stroke;
    ui.painter().rect_stroke(Rect::from_min_max(rect.min + vec2(0.0, 8.0), rect.max), 4, s, StrokeKind::Inside);
    let galley = ui.painter().layout_no_wrap(title.to_owned(), FontId::proportional(13.0), ui.visuals().text_color());
    let tpos = rect.min + vec2(10.0, 0.0);
    ui.painter().rect_filled(Rect::from_min_size(tpos - vec2(4.0, 0.0), galley.size() + vec2(8.0, 0.0)), 0, ui.visuals().panel_fill);
    ui.painter().galley(tpos, galley, ui.visuals().text_color());
}

fn radio_group(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    titled_frame(ui, rect, &c.text("Caption"));
    let list = items(c);
    let idx = c.i64("ItemIndex", 0);
    let cols = c.i64("Columns", 1).clamp(1, 8) as usize;
    let per_col = list.len().div_ceil(cols).max(1);
    let client = Rect::from_min_max(rect.min + vec2(8.0, 22.0), rect.max - vec2(6.0, 4.0));
    let cw = client.width() / cols as f32;
    let mut chosen = None;
    for (i, it) in list.iter().enumerate() {
        let cell = Rect::from_min_size(client.min + vec2((i / per_col) as f32 * cw, (i % per_col) as f32 * 22.0), vec2(cw, 22.0));
        let mut sub = child_ui(ui, c, cell, Layout::left_to_right(egui::Align::Center));
        sub.push_id(i, |ui| {
            if ui.radio(idx == i as i64, it).clicked() {
                chosen = Some(i);
            }
        });
    }
    if let Some(i) = chosen.filter(|i| *i as i64 != idx && !r.design) {
        c.set("ItemIndex", Value::Int(i as i64));
        r.emit(c, "OnChange", list[i].clone());
    }
}

fn menu_button(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let list = items(c);
    let mut clicked = None;
    let mut sub = child_ui(ui, c, rect, Layout::left_to_right(egui::Align::Center));
    sub.spacing_mut().interact_size = rect.size();
    sub.menu_button(c.text("Caption"), |ui| {
        for it in &list {
            if it.trim() == "-" {
                ui.separator();
            } else if ui.button(it).clicked() {
                clicked = Some(it.clone());
            }
        }
    });
    if let Some(it) = clicked {
        r.emit(c, "OnItemClick", it);
    }
}

// ------------------------------------------------------------------ Supplément

fn icon_button(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let resp = ui.put(rect, egui::Button::new(""));
    let st = icon_style(ui);
    let text = c.text("Caption");
    let col = ui.visuals().text_color();
    if c.bool("IconTop", false) {
        let s = (rect.height() - 24.0).clamp(12.0, 40.0);
        paint_icon(ui.painter(), Rect::from_center_size(pos2(rect.center().x, rect.min.y + 4.0 + s / 2.0), Vec2::splat(s)), &c.text("Icon"), &st);
        ui.painter().text(pos2(rect.center().x, rect.max.y - 10.0), Align2::CENTER_CENTER, text, FontId::proportional(12.5), col);
    } else {
        let s = (rect.height() - 8.0).clamp(10.0, 32.0);
        let g = ui.painter().layout_no_wrap(text, FontId::proportional(13.5), col);
        let total = s + 6.0 + g.size().x;
        let x0 = rect.center().x - total / 2.0;
        paint_icon(ui.painter(), Rect::from_min_size(pos2(x0, rect.center().y - s / 2.0), Vec2::splat(s)), &c.text("Icon"), &st);
        ui.painter().galley(pos2(x0 + s + 6.0, rect.center().y - g.size().y / 2.0), g, col);
    }
    if resp.clicked() {
        r.emit(c, "OnClick", "");
    }
}

fn speed_button(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let down = c.bool("Down", false);
    let resp = ui.put(rect, egui::Button::new("").selected(down).frame_when_inactive(false));
    let s = (rect.width().min(rect.height()) - 8.0).max(8.0);
    paint_icon(ui.painter(), Rect::from_center_size(rect.center(), Vec2::splat(s)), &c.text("Icon"), &icon_style(ui));
    if resp.clicked() && !r.design {
        let group = c.i64("GroupIndex", 0);
        let mut state = down;
        if c.bool("AllowUp", false) || group > 0 {
            state = if group > 0 { true } else { !down };
            c.set("Down", Value::Bool(state));
            if group > 0 {
                r.radio_checked.push((c.name.clone(), format!("speed:{group}")));
            }
        }
        r.emit(c, "OnClick", state.to_string());
    }
}

fn labeled_edit(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let lw = (c.f64("LabelWidth", 80.0) as f32).clamp(0.0, rect.width() - 20.0);
    let label_r = Rect::from_min_max(rect.min, pos2(rect.min.x + lw - 4.0, rect.max.y));
    ui.painter_at(label_r).text(
        label_r.left_center() + vec2(2.0, 0.0),
        Align2::LEFT_CENTER,
        c.text("Caption"),
        FontId::proportional(14.0),
        ui.visuals().text_color(),
    );
    let edit = Rect::from_min_max(pos2(rect.min.x + lw, rect.min.y), rect.max);
    let mut s = c.text("Text");
    let resp = ui.put(edit, egui::TextEdit::singleline(&mut s).hint_text(c.text("TextHint")).align(Align2::LEFT_CENTER));
    if resp.changed() {
        c.set("Text", Value::Text(s.clone()));
        r.emit(c, "OnChange", s.clone());
    }
    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        r.emit(c, "OnEnter", s);
    }
}

fn color_button(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let mut col = c.color("Color").map(rgba).unwrap_or(Color32::from_rgb(139, 92, 246));
    let mut sub = child_ui(ui, c, rect, Layout::left_to_right(egui::Align::Center));
    sub.spacing_mut().interact_size = rect.size();
    if egui::color_picker::color_edit_button_srgba(&mut sub, &mut col, egui::color_picker::Alpha::OnlyBlend).changed() && !r.design {
        c.set("Color", Value::Color(col.to_srgba_unmultiplied()));
        r.emit(c, "OnChange", hex(col));
    }
}

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn date_picker(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let txt = c.text("Date");
    let mut it = txt.split('-').map(|s| s.trim().parse::<i64>().unwrap_or(1));
    let (mut y, mut m, mut d) = (it.next().unwrap_or(2026), it.next().unwrap_or(1).clamp(1, 12), it.next().unwrap_or(1));
    d = d.clamp(1, days_in_month(y, m));
    let before = (y, m, d);
    let mut sub = child_ui(ui, c, rect, Layout::left_to_right(egui::Align::Center));
    sub.spacing_mut().item_spacing.x = 3.0;
    let w = ((rect.width() - 24.0) / 4.0).max(24.0);
    sub.add_sized(vec2(w, rect.height()), egui::DragValue::new(&mut d).range(1..=days_in_month(y, m)).speed(0.1));
    sub.label("/");
    sub.add_sized(vec2(w, rect.height()), egui::DragValue::new(&mut m).range(1..=12).speed(0.1));
    sub.label("/");
    sub.add_sized(vec2(w * 1.6, rect.height()), egui::DragValue::new(&mut y).range(1900..=2200).speed(0.2));
    d = d.clamp(1, days_in_month(y, m));
    if (y, m, d) != before && !r.design {
        let s = format!("{y:04}-{m:02}-{d:02}");
        c.set("Date", Value::Text(s.clone()));
        r.emit(c, "OnChange", s);
    }
}

fn shape(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let brush = c.color("Brush").map(rgba).unwrap_or(Color32::TRANSPARENT);
    let pen = Stroke::new(c.f64("PenWidth", 1.5) as f32, c.color("Pen").map(rgba).unwrap_or(Color32::WHITE));
    let p = ui.painter();
    let inner = rect.shrink(pen.width / 2.0 + 0.5);
    let sq = Rect::from_center_size(inner.center(), Vec2::splat(inner.width().min(inner.height())));
    match c.text("Shape").as_str() {
        "Rectangle arrondi" => {
            p.rect(inner, inner.height().min(inner.width()) * 0.2, brush, pen, StrokeKind::Middle);
        }
        "Ellipse" => {
            p.add(Shape::ellipse_filled(inner.center(), inner.size() / 2.0, brush));
            p.add(Shape::ellipse_stroke(inner.center(), inner.size() / 2.0, pen));
        }
        "Cercle" => {
            p.circle(sq.center(), sq.width() / 2.0, brush, pen);
        }
        "Carré" => {
            p.rect(sq, 0, brush, pen, StrokeKind::Middle);
        }
        "Triangle" => {
            p.add(Shape::convex_polygon(vec![inner.center_top(), inner.right_bottom(), inner.left_bottom()], brush, pen));
        }
        "Losange" => {
            p.add(Shape::convex_polygon(vec![inner.center_top(), inner.right_center(), inner.center_bottom(), inner.left_center()], brush, pen));
        }
        _ => {
            p.rect(inner, 0, brush, pen, StrokeKind::Middle);
        }
    }
    if ui.interact(rect, ui.scope_id().with(("shape", c.name.as_str())), Sense::click()).clicked() {
        r.emit(c, "OnClick", "");
    }
}

fn bevel(ui: &mut Ui, c: &Component, rect: Rect) {
    let dark = Stroke::new(1.0, Color32::from_black_alpha(140));
    let light = Stroke::new(1.0, Color32::from_white_alpha(70));
    let (a, b) = if c.bool("Raised", false) { (light, dark) } else { (dark, light) };
    let p = ui.painter();
    let r1 = rect.shrink(0.5);
    let r2 = r1.translate(vec2(1.0, 1.0));
    match c.text("Shape").as_str() {
        "Boîte" => {
            p.rect_filled(rect, 0, if c.bool("Raised", false) { Color32::from_white_alpha(10) } else { Color32::from_black_alpha(40) });
            p.line_segment([r1.left_bottom(), r1.left_top()], a);
            p.line_segment([r1.left_top(), r1.right_top()], a);
            p.line_segment([r1.right_top(), r1.right_bottom()], b);
            p.line_segment([r1.right_bottom(), r1.left_bottom()], b);
        }
        "Ligne haute" => {
            p.hline(r1.x_range(), r1.min.y, a);
            p.hline(r1.x_range(), r1.min.y + 1.0, b);
        }
        "Ligne basse" => {
            p.hline(r1.x_range(), r1.max.y - 1.0, a);
            p.hline(r1.x_range(), r1.max.y, b);
        }
        "Ligne gauche" => {
            p.vline(r1.min.x, r1.y_range(), a);
            p.vline(r1.min.x + 1.0, r1.y_range(), b);
        }
        "Ligne droite" => {
            p.vline(r1.max.x - 1.0, r1.y_range(), a);
            p.vline(r1.max.x, r1.y_range(), b);
        }
        _ => {
            p.rect_stroke(r1.with_max_x(r1.max.x - 1.0).with_max_y(r1.max.y - 1.0), 0, a, StrokeKind::Middle);
            p.rect_stroke(r2.with_max_x(r2.max.x - 1.0).with_max_y(r2.max.y - 1.0), 0, b, StrokeKind::Middle);
        }
    }
}

// ------------------------------------------------------------------ Conteneurs

/// Hauteur de l'en-tête d'un Expander.
pub(super) const EXPANDER_HEAD: f32 = 24.0;

fn expander(ui: &mut Ui, c: &mut Component, rect: Rect, path: &mut Path, r: &mut Renderer) {
    let open = c.bool("Expanded", true);
    let head = Rect::from_min_size(rect.min, vec2(rect.width(), EXPANDER_HEAD));
    let v = ui.visuals();
    let s = v.widgets.noninteractive.bg_stroke;
    if open {
        ui.painter().rect_stroke(rect, 4, s, StrokeKind::Inside);
    }
    let resp = ui.interact(head, ui.scope_id().with(("expander", c.name.as_str())), Sense::click());
    let fill = if resp.hovered() { v.widgets.hovered.weak_bg_fill } else { v.widgets.inactive.weak_bg_fill };
    ui.painter().rect_filled(head, 4, fill);
    let tc = v.text_color();
    let ctr = head.left_center() + vec2(12.0, 0.0);
    let tri = if open {
        vec![ctr + vec2(-4.0, -2.5), ctr + vec2(4.0, -2.5), ctr + vec2(0.0, 3.0)]
    } else {
        vec![ctr + vec2(-2.5, -4.0), ctr + vec2(3.0, 0.0), ctr + vec2(-2.5, 4.0)]
    };
    ui.painter().add(Shape::convex_polygon(tri, tc, Stroke::NONE));
    ui.painter().text(head.left_center() + vec2(24.0, 0.0), Align2::LEFT_CENTER, c.text("Caption"), FontId::proportional(13.5), tc);
    if resp.clicked() && !r.design {
        c.set("Expanded", Value::Bool(!open));
        r.emit(c, "OnChange", (!open).to_string());
    }
    // en conception, on montre toujours le contenu pour pouvoir y déposer des composants
    if open || r.design {
        render_children(ui, c, rect, path, r);
    }
}

// ------------------------------------------------------------------ Listes et données

fn list_frame(ui: &Ui, rect: Rect) {
    ui.painter().rect_filled(rect, 2, ui.visuals().extreme_bg_color);
    ui.painter().rect_stroke(rect, 2, ui.visuals().widgets.noninteractive.bg_stroke, StrokeKind::Inside);
}

fn check_list(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    list_frame(ui, rect);
    let list = items(c);
    let mut checked: Vec<usize> = c.text("Checked").split(';').filter_map(|s| s.trim().parse().ok()).collect();
    let mut toggled = None;
    let mut sub = child_ui(ui, c, rect.shrink(3.0), Layout::top_down(egui::Align::Min));
    egui::ScrollArea::vertical().id_salt(("checklist", c.name.as_str())).auto_shrink(false).show(&mut sub, |ui| {
        for (i, it) in list.iter().enumerate() {
            let mut b = checked.contains(&i);
            if ui.checkbox(&mut b, it).changed() {
                toggled = Some((i, b));
            }
        }
    });
    if let Some((i, b)) = toggled.filter(|_| !r.design) {
        checked.retain(|x| *x != i);
        if b {
            checked.push(i);
            checked.sort_unstable();
        }
        c.set("Checked", Value::Text(checked.iter().map(usize::to_string).collect::<Vec<_>>().join(";")));
        r.emit(c, "OnChange", format!("{i};{b}"));
    }
}

/// Nœud d'arborescence décrit par son indentation (2 espaces par niveau).
fn depth(line: &str) -> usize {
    (line.len() - line.trim_start().len()) / 2
}

/// Composant qui possède le clavier (dernier TreeView / HexView cliqué).
pub(super) fn keyboard_owner(ui: &Ui) -> String {
    ui.data_mut(|d| d.get_temp::<String>(egui::Id::unique("uidecraft-clavier"))).unwrap_or_default()
}

pub(super) fn take_keyboard(ui: &Ui, name: &str) {
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("uidecraft-clavier"), name.to_owned()));
}

struct TreeCtx<'a> {
    name: &'a str,
    lines: &'a [&'a str],
    selected: &'a [String],
    focus: &'a str,
    /// Nœuds visibles dans l'ordre d'affichage (pour la navigation au clavier).
    visible: Vec<(String, bool)>,
    clicked: Option<(String, egui::Modifiers)>,
    dbl: Option<String>,
}

fn node_id(name: &str, path: &str) -> egui::Id {
    egui::Id::unique(("uidecraft-noeud", name, path))
}

fn tree_rows(ui: &mut Ui, t: &mut TreeCtx, mut i: usize, level: usize, prefix: &str) -> usize {
    while i < t.lines.len() {
        let d = depth(t.lines[i]);
        if d < level {
            break;
        }
        let label = t.lines[i].trim().to_owned();
        let path = if prefix.is_empty() { label.clone() } else { format!("{prefix}/{label}") };
        let has_children = t.lines.get(i + 1).is_some_and(|n| depth(n) > d);
        t.visible.push((path.clone(), has_children));
        let sel = t.selected.contains(&path);
        let focused = t.focus == path;
        let handle = |ui: &mut Ui, t: &mut TreeCtx| {
            let resp = ui.selectable_label(sel, &label);
            if focused && !sel {
                ui.painter().rect_stroke(resp.rect, 2, ui.visuals().selection.stroke, StrokeKind::Inside);
            }
            if resp.double_clicked() {
                t.dbl = Some(path.clone());
            } else if resp.clicked() {
                t.clicked = Some((path.clone(), ui.input(|i| i.modifiers)));
            }
        };
        if has_children {
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), node_id(t.name, &path), true)
                .show_header(ui, |ui| handle(ui, t))
                .body(|ui| tree_rows(ui, t, i + 1, d + 1, &path));
            i += 1;
            while i < t.lines.len() && depth(t.lines[i]) > d {
                i += 1;
            }
        } else {
            ui.horizontal(|ui| {
                ui.add_space(18.0);
                handle(ui, t);
            });
            i += 1;
        }
    }
    i
}

fn tree_view(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    list_frame(ui, rect);
    let text = c.text("Items");
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let multi = c.bool("MultiSelect", false);
    let selected: Vec<String> = c.text("Selected").split(';').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect();
    let focus_id = ui.scope_id().with(("tree-focus", c.name.as_str()));
    let focus: String = ui.data_mut(|d| d.get_temp(focus_id)).or_else(|| selected.last().cloned()).unwrap_or_default();
    let mut t = TreeCtx { name: &c.name, lines: &lines, selected: &selected, focus: &focus, visible: Vec::new(), clicked: None, dbl: None };
    let mut sub = child_ui(ui, c, rect.shrink(3.0), Layout::top_down(egui::Align::Min));
    egui::ScrollArea::both().id_salt(("tree", c.name.as_str())).auto_shrink(false).show(&mut sub, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        tree_rows(ui, &mut t, 0, 0, "");
    });
    let TreeCtx { visible, clicked, mut dbl, .. } = t;
    if r.design {
        return;
    }
    let mut new_sel = selected.clone();
    let mut new_focus = focus.clone();
    if let Some((p, m)) = clicked {
        take_keyboard(ui, &c.name);
        if multi && m.command {
            if let Some(k) = new_sel.iter().position(|x| *x == p) {
                new_sel.remove(k);
            } else {
                new_sel.push(p.clone());
            }
        } else if multi && m.shift && !focus.is_empty() {
            let a = visible.iter().position(|v| v.0 == focus);
            let b = visible.iter().position(|v| v.0 == p);
            if let (Some(a), Some(b)) = (a, b) {
                new_sel = visible[a.min(b)..=a.max(b)].iter().map(|v| v.0.clone()).collect();
            }
        } else {
            new_sel = vec![p.clone()];
        }
        new_focus = p;
    }
    // clavier : flèches haut / bas, gauche (replier / parent), droite (déplier), Entrée
    if keyboard_owner(ui) == c.name && !ui.ctx().egui_wants_keyboard_input() && !visible.is_empty() {
        let pos = visible.iter().position(|v| v.0 == new_focus);
        let (up, down, left, right, enter, shift) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowUp),
                i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Enter),
                i.modifiers.shift,
            )
        });
        let mut moved = None;
        if down {
            moved = Some(pos.map_or(0, |p| (p + 1).min(visible.len() - 1)));
        } else if up {
            moved = Some(pos.map_or(0, |p| p.saturating_sub(1)));
        }
        if let Some(k) = pos {
            let (path, has_children) = &visible[k];
            let id = node_id(&c.name, path);
            let mut st = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);
            if right && *has_children && !st.is_open() {
                st.set_open(true);
                st.store(ui.ctx());
            } else if left {
                if *has_children && st.is_open() {
                    st.set_open(false);
                    st.store(ui.ctx());
                } else if let Some((parent, _)) = path.rsplit_once('/') {
                    moved = visible.iter().position(|v| v.0 == parent);
                }
            }
            if enter {
                dbl = Some(path.clone());
            }
        }
        if let Some(k) = moved {
            new_focus = visible[k].0.clone();
            if multi && shift {
                if !new_sel.contains(&new_focus) {
                    new_sel.push(new_focus.clone());
                }
            } else {
                new_sel = vec![new_focus.clone()];
            }
        }
    }
    ui.data_mut(|d| d.insert_temp(focus_id, new_focus));
    if new_sel != selected {
        let joined = new_sel.join(";");
        c.set("Selected", Value::Text(joined.clone()));
        r.emit(c, "OnChange", joined);
    }
    if let Some(p) = dbl {
        r.emit(c, "OnDblClick", p);
    }
}

fn string_grid(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    list_frame(ui, rect);
    let cols: Vec<String> = c.text("Columns").split(';').map(|s| s.trim().to_owned()).collect();
    let rows_txt = c.text("Rows");
    let mut rows: Vec<Vec<String>> = rows_txt.lines().map(|l| l.split(';').map(str::to_owned).collect()).collect();
    for row in &mut rows {
        row.resize(cols.len(), String::new());
    }
    let editable = c.bool("Editable", false) && !r.design;
    let sel = c.i64("Row", -1);
    let col_w = ((rect.width() - 10.0) / cols.len().max(1) as f32).max(40.0);
    let (mut select, mut edited) = (None, None);
    let mut sub = child_ui(ui, c, rect.shrink(2.0), Layout::top_down(egui::Align::Min));
    egui::ScrollArea::both().id_salt(("grid", c.name.as_str())).auto_shrink(false).show(&mut sub, |ui| {
        egui::Grid::new(("grid", c.name.as_str()))
            .striped(c.bool("Striped", true))
            .min_col_width(col_w)
            .max_col_width(col_w)
            .spacing(vec2(4.0, 3.0))
            .show(ui, |ui| {
                for h in &cols {
                    // même marge que les cellules pour que les colonnes restent alignées
                    ui.horizontal(|ui| {
                        ui.add_space(ui.spacing().button_padding.x);
                        ui.label(RichText::new(h).strong());
                    });
                }
                ui.end_row();
                for (ri, row) in rows.iter_mut().enumerate() {
                    for (ci, cell) in row.iter_mut().enumerate() {
                        if editable {
                            if ui.add(egui::TextEdit::singleline(cell).desired_width(col_w - 4.0)).changed() {
                                edited = Some((ri, ci, cell.clone()));
                            }
                        } else if ui.add(egui::Button::selectable(sel == ri as i64, cell.as_str()).frame_when_inactive(false)).clicked() {
                            select = Some(ri);
                        }
                    }
                    ui.end_row();
                }
            });
    });
    if r.design {
        return;
    }
    if let Some(ri) = select.filter(|ri| *ri as i64 != sel) {
        c.set("Row", Value::Int(ri as i64));
        r.emit(c, "OnSelect", ri.to_string());
    }
    if let Some((ri, ci, text)) = edited {
        let joined: Vec<String> = rows.iter().map(|row| row.join(";")).collect();
        c.set("Rows", Value::Text(joined.join("\n")));
        r.emit(c, "OnCellChange", format!("{ri};{ci};{text}"));
    }
}

fn chart(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    list_frame(ui, rect);
    let vals: Vec<f64> = c.text("Values").split(';').filter_map(|s| s.trim().replace(',', ".").parse().ok()).collect();
    let col = c.color("Color").map(rgba).unwrap_or(Color32::from_rgb(139, 92, 246));
    let title = c.text("Title");
    let top = if title.is_empty() { 8.0 } else { 24.0 };
    let plot = Rect::from_min_max(rect.min + vec2(34.0, top), rect.max - vec2(8.0, 18.0));
    let p = ui.painter_at(rect);
    let weak = ui.visuals().weak_text_color();
    if !title.is_empty() {
        p.text(pos2(rect.center().x, rect.min.y + 12.0), Align2::CENTER_CENTER, &title, FontId::proportional(13.0), ui.visuals().text_color());
    }
    let (mut lo, mut hi) = (c.f64("Min", 0.0), c.f64("Max", 10.0));
    if c.bool("AutoScale", true) && !vals.is_empty() {
        lo = vals.iter().copied().fold(f64::INFINITY, f64::min).min(0.0);
        hi = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    }
    if hi <= lo {
        hi = lo + 1.0;
    }
    let grid = Stroke::new(1.0, weak.gamma_multiply(0.3));
    for k in 0..=4 {
        let y = plot.max.y - plot.height() * k as f32 / 4.0;
        p.hline(plot.x_range(), y, grid);
        let v = lo + (hi - lo) * k as f64 / 4.0;
        p.text(
            pos2(plot.min.x - 4.0, y),
            Align2::RIGHT_CENTER,
            format!("{v:.4}").trim_end_matches('0').trim_end_matches('.'),
            FontId::proportional(10.0),
            weak,
        );
    }
    p.line_segment([plot.left_bottom(), plot.right_bottom()], Stroke::new(1.0, weak));
    p.line_segment([plot.left_bottom(), plot.left_top()], Stroke::new(1.0, weak));
    if vals.is_empty() {
        return;
    }
    let n = vals.len();
    let kind = c.text("Kind");
    let bars = kind == "Histogramme";
    let x_of = |i: usize| {
        if bars {
            plot.min.x + plot.width() * (i as f32 + 0.5) / n as f32
        } else if n == 1 {
            plot.center().x
        } else {
            plot.min.x + plot.width() * i as f32 / (n - 1) as f32
        }
    };
    let y_of = |v: f64| plot.max.y - plot.height() * ((v - lo) / (hi - lo)) as f32;
    let pts: Vec<Pos2> = vals.iter().enumerate().map(|(i, v)| pos2(x_of(i), y_of(*v))).collect();
    match kind.as_str() {
        "Histogramme" => {
            let bw = (plot.width() / n as f32 * 0.7).max(2.0);
            let base = y_of(0.0f64.clamp(lo, hi));
            for q in &pts {
                p.rect_filled(Rect::from_two_pos(pos2(q.x - bw / 2.0, q.y), pos2(q.x + bw / 2.0, base)), 2, col.gamma_multiply(0.85));
            }
        }
        "Points" => {
            for q in &pts {
                p.circle_filled(*q, 3.5, col);
            }
        }
        _ => {
            p.add(Shape::line(pts.clone(), Stroke::new(2.0, col)));
            for q in &pts {
                p.circle_filled(*q, 2.5, col);
            }
        }
    }
    let resp = ui.interact(plot, ui.scope_id().with(("chart", c.name.as_str())), Sense::click());
    if let Some(pos) = resp.hover_pos() {
        let (i, q) = pts
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1.x - pos.x).abs().total_cmp(&(b.1.x - pos.x).abs()))
            .map(|(i, q)| (i, *q))
            .unwrap_or((0, pts[0]));
        p.circle_stroke(q, 5.0, Stroke::new(1.5, ui.visuals().strong_text_color()));
        p.text(q + vec2(0.0, -10.0), Align2::CENTER_BOTTOM, format!("{}", vals[i]), FontId::proportional(11.0), ui.visuals().strong_text_color());
        if resp.clicked() {
            r.emit(c, "OnClick", i.to_string());
        }
    }
}

// ------------------------------------------------------------------ Système

fn splitter(ui: &mut Ui, c: &Component, rect: Rect, r: &mut Renderer) {
    use crate::model::Align;
    let vertical = matches!(c.align, Align::Left | Align::Right | Align::None) && rect.height() >= rect.width();
    let resp = ui.interact(rect, ui.scope_id().with(("splitter", c.name.as_str())), Sense::drag());
    let v = ui.visuals();
    let active = resp.hovered() || resp.dragged();
    if active || r.design {
        ui.painter().rect_filled(rect, 1, if resp.dragged() { v.selection.bg_fill.gamma_multiply(0.6) } else { v.widgets.hovered.weak_bg_fill });
    }
    // poignée : trois points au centre
    let col = if active { v.strong_text_color() } else { v.weak_text_color() };
    for k in -1..=1 {
        let off = if vertical { vec2(0.0, k as f32 * 5.0) } else { vec2(k as f32 * 5.0, 0.0) };
        ui.painter().circle_filled(rect.center() + off, 1.3, col);
    }
    if r.design {
        return;
    }
    if active {
        ui.ctx().set_cursor_icon(if vertical { egui::CursorIcon::ResizeHorizontal } else { egui::CursorIcon::ResizeVertical });
    }
    if resp.dragged() || resp.drag_stopped() {
        let d = resp.drag_delta();
        let delta = if vertical { d.x } else { d.y };
        if delta != 0.0 || resp.drag_stopped() {
            r.split_drag = Some((c.name.clone(), delta, resp.drag_stopped()));
        }
    }
}

/// Vignette d'un composant non visuel (Timer, dialogues) en conception ; rien à l'exécution.
fn nonvisual_tile(ui: &mut Ui, rect: Rect, icon: &str) {
    let v = ui.visuals();
    ui.painter().rect(rect, 4, v.widgets.inactive.weak_bg_fill, v.widgets.noninteractive.bg_stroke, StrokeKind::Inside);
    paint_icon(ui.painter(), rect.shrink(4.0), icon, &icon_style(ui));
}

fn timer(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    if r.design {
        nonvisual_tile(ui, rect, "Timer");
        return;
    }
    if !c.bool("Enabled", true) {
        return;
    }
    let interval = c.i64("Interval", 1000).max(10) as f64 / 1000.0;
    let id = ui.scope_id().with(("timer", c.name.as_str()));
    let now = ui.input(|i| i.time);
    let last = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(id, || now));
    if now - last >= interval {
        ui.data_mut(|d| d.insert_temp(id, now));
        r.emit(c, "OnTimer", "");
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(interval));
    } else {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(interval - (now - last)));
    }
}

// ------------------------------------------------------------------ MakerCraft

/// Couleur d'une jauge selon les seuils (vert, orange au-delà de Warning, rouge au-delà de Critical).
fn zone_color(v: f64, warn: f64, crit: f64) -> Color32 {
    if v >= crit {
        Color32::from_rgb(230, 70, 70)
    } else if v >= warn {
        Color32::from_rgb(245, 158, 11)
    } else {
        Color32::from_rgb(139, 92, 246)
    }
}

fn fmt_scale(v: f64) -> String {
    let s = format!("{v:.1}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn gauge(ui: &mut Ui, c: &Component, rect: Rect) {
    let (lo, hi) = (c.f64("Min", 0.0), c.f64("Max", 100.0).max(c.f64("Min", 0.0) + 1e-6));
    let v = c.f64("Value", 0.0);
    let warn = c.f64("Warning", hi);
    let crit = c.f64("Critical", hi).max(warn);
    let dec = c.i64("Decimals", 0).clamp(0, 6) as usize;
    let scale = c.bool("ShowScale", true);
    let frac = |x: f64| ((x - lo) / (hi - lo)).clamp(0.0, 1.0) as f32;
    let f = frac(v);
    let col = zone_color(v, warn, crit);
    let amber = Color32::from_rgb(245, 158, 11);
    let red = Color32::from_rgb(230, 70, 70);
    let track = ui.visuals().widgets.inactive.weak_bg_fill;
    let tc = ui.visuals().strong_text_color();
    let weak = ui.visuals().weak_text_color();
    let label = format!("{v:.dec$} {}", c.text("Caption"));
    let p = ui.painter_at(rect);
    let kind = c.text("Kind");
    match kind.as_str() {
        "Barre horizontale" | "Barre verticale" => {
            let vert = kind == "Barre verticale";
            let bar = if vert {
                Rect::from_min_max(rect.min + vec2(rect.width() * 0.3, 4.0), rect.max - vec2(rect.width() * 0.3, 20.0))
            } else {
                Rect::from_min_max(rect.min + vec2(4.0, rect.height() * 0.25), rect.max - vec2(4.0, rect.height() * 0.45))
            };
            p.rect_filled(bar, 3, track);
            // bandes de seuil estompées derrière le remplissage
            let band = |a: f32, b: f32| {
                if vert {
                    Rect::from_min_max(pos2(bar.min.x, bar.max.y - bar.height() * b), pos2(bar.max.x, bar.max.y - bar.height() * a))
                } else {
                    Rect::from_min_max(pos2(bar.min.x + bar.width() * a, bar.min.y), pos2(bar.min.x + bar.width() * b, bar.max.y))
                }
            };
            p.rect_filled(band(frac(warn), frac(crit)), 0, amber.gamma_multiply(0.25));
            p.rect_filled(band(frac(crit), 1.0), 0, red.gamma_multiply(0.25));
            p.rect_filled(band(0.0, f), 3, col);
            if scale && !vert {
                for k in 0..=4 {
                    let x = bar.min.x + bar.width() * k as f32 / 4.0;
                    p.vline(x, bar.max.y..=bar.max.y + 3.0, Stroke::new(1.0, weak));
                }
            }
            p.text(pos2(rect.center().x, rect.max.y - 9.0), Align2::CENTER_CENTER, label, FontId::proportional(13.0), tc);
        }
        "Anneau" => {
            // anneau complet (ProgressRing) : valeur au centre
            let radius = (rect.width().min(rect.height()) / 2.0 - 6.0).max(8.0);
            let center = rect.center();
            let w = (radius * 0.2).max(3.0);
            let top = PI / 2.0;
            p.add(Shape::line(arc(center, radius, top, top - 2.0 * PI), Stroke::new(w, track)));
            if f > 0.0 {
                p.add(Shape::line(arc(center, radius, top, top - 2.0 * PI * f), Stroke::new(w, col)));
            }
            p.text(center, Align2::CENTER_CENTER, label, FontId::proportional((radius * 0.38).clamp(10.0, 26.0)), tc);
        }
        _ => {
            // arc de 240° (de 210° à -30°)
            let radius = (rect.width() / 2.0 - 6.0).min(rect.height() * 0.62).max(10.0);
            let center = pos2(rect.center().x, rect.min.y + radius + 6.0);
            let (a0, a1) = (210f32.to_radians(), (-30f32).to_radians());
            let ang = |t: f32| a0 + (a1 - a0) * t;
            let w = (radius * 0.16).max(3.0);
            let (fw, fc) = (frac(warn), frac(crit));
            p.add(Shape::line(arc(center, radius, a0, ang(fw)), Stroke::new(w, track)));
            p.add(Shape::line(arc(center, radius, ang(fw), ang(fc)), Stroke::new(w, amber.gamma_multiply(0.45))));
            p.add(Shape::line(arc(center, radius, ang(fc), a1), Stroke::new(w, red.gamma_multiply(0.45))));
            if kind == "Arc" {
                p.add(Shape::line(arc(center, radius, a0, ang(f)), Stroke::new(w, col)));
            }
            if scale || kind != "Arc" {
                for k in 0..=10 {
                    let a = ang(k as f32 / 10.0);
                    let dir = vec2(a.cos(), -a.sin());
                    let len = if k % 5 == 0 { 1.6 } else { 1.1 };
                    p.line_segment([center + dir * (radius - w * 0.6), center + dir * (radius - w * (0.6 + len))], Stroke::new(1.0, weak));
                    if scale && k % 5 == 0 && radius > 34.0 {
                        let val = lo + (hi - lo) * k as f64 / 10.0;
                        p.text(
                            center + dir * (radius - w * 3.4),
                            Align2::CENTER_CENTER,
                            fmt_scale(val),
                            FontId::proportional((radius * 0.13).clamp(8.0, 12.0)),
                            weak,
                        );
                    }
                }
            }
            if kind != "Arc" {
                let a = ang(f);
                let tip = center + vec2(a.cos(), -a.sin()) * (radius - w);
                p.line_segment([center, tip], Stroke::new(2.5, col));
                p.circle_filled(center, (radius * 0.08).max(3.0), col);
            }
            let fs = (radius * 0.24).clamp(11.0, 22.0);
            p.text(pos2(center.x, (center.y + radius * 0.62).min(rect.max.y - fs * 0.7)), Align2::CENTER_CENTER, label, FontId::proportional(fs), tc);
        }
    }
}

fn knob(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let lo = c.f64("Min", 0.0);
    let hi = c.f64("Max", 100.0).max(lo + 1e-6);
    let log = c.bool("Logarithmic", false) && lo > 0.0;
    let step = c.f64("Step", 0.0).max(0.0);
    let turns = c.f64("Turns", 0.75).clamp(0.1, 10.0) as f32;
    let dec = c.i64("Decimals", 0).clamp(0, 6) as usize;
    // valeur <-> position 0..1 (linéaire ou logarithmique)
    let to_t = |v: f64| if log { ((v.ln() - lo.ln()) / (hi.ln() - lo.ln())) as f32 } else { ((v - lo) / (hi - lo)) as f32 };
    let from_t = |t: f32| {
        let t = f64::from(t.clamp(0.0, 1.0));
        let v = if log { (lo.ln() + t * (hi.ln() - lo.ln())).exp() } else { lo + t * (hi - lo) };
        if step > 0.0 { (lo + ((v - lo) / step).round() * step).clamp(lo, hi) } else { v }
    };
    let old = c.f64("Position", 0.0).clamp(lo, hi);
    let mut t = to_t(old);
    let mut touched = false;
    let cap = c.text("Caption");
    let dial = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.max.y - if cap.is_empty() { 0.0 } else { 18.0 }));
    let radius = (dial.width().min(dial.height()) / 2.0 - 4.0).max(6.0);
    let center = dial.center();
    let resp = ui.interact(
        Rect::from_center_size(center, Vec2::splat(radius * 2.0)),
        ui.scope_id().with(("knob", c.name.as_str())),
        Sense::click_and_drag(),
    );
    if !r.design {
        // la position fine est gardée à part pour que l'accrochage (Step) ne bloque pas le glissé
        let raw_id = ui.scope_id().with(("knob-brut", c.name.as_str()));
        if resp.drag_started() {
            ui.data_mut(|d| d.insert_temp(raw_id, t));
        }
        if resp.dragged() {
            let d = resp.drag_delta();
            let fine = if ui.input(|i| i.modifiers.shift) { 0.2 } else { 1.0 };
            let raw = ui.data_mut(|dd| dd.get_temp::<f32>(raw_id)).unwrap_or(t) + (d.x - d.y) / (200.0 * turns.max(0.75)) * fine;
            ui.data_mut(|dd| dd.insert_temp(raw_id, raw.clamp(0.0, 1.0)));
            t = to_t(from_t(raw));
            touched = true;
        }
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let inc = if step > 0.0 { to_t((from_t(t) + step * f64::from(scroll.signum())).clamp(lo, hi)) - t } else { scroll.signum() / 100.0 };
                t = to_t(from_t(t + inc));
                touched = true;
            }
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }
        if resp.double_clicked() {
            t = to_t(c.f64("Default", lo).clamp(lo, hi));
            touched = true;
        }
    }
    // sans action de l'utilisateur, on garde la valeur exacte (pas d'arrondi parasite)
    let v = if touched { from_t(t) } else { old };
    let t = to_t(v);
    // course : `turns` tours, centrée en haut
    let sweep = turns * 2.0 * PI;
    let a0 = PI / 2.0 + sweep.min(2.0 * PI * 0.999) / 2.0;
    let a = PI / 2.0 + sweep / 2.0 - sweep * t;
    let a1 = a0 - sweep.min(2.0 * PI * 0.999);
    let vis = ui.visuals();
    let accent = Color32::from_rgb(139, 92, 246);
    let yellow = Color32::from_rgb(250, 204, 21);
    let p = ui.painter();
    p.add(Shape::line(arc(center, radius, a0, a1), Stroke::new(3.0, vis.widgets.inactive.weak_bg_fill)));
    if turns <= 1.0 {
        p.add(Shape::line(arc(center, radius, a0, a), Stroke::new(3.0, accent)));
    } else {
        // multi-tours : nombre de tours affiché, arc du tour en cours
        let done = (sweep * t) / (2.0 * PI);
        let frac_turn = done.fract();
        p.add(Shape::line(arc(center, radius, PI / 2.0, PI / 2.0 - 2.0 * PI * frac_turn), Stroke::new(3.0, accent)));
        p.text(
            center - vec2(0.0, radius * 0.35),
            Align2::CENTER_CENTER,
            format!("{}t", done.floor() as i32),
            FontId::proportional((radius * 0.22).clamp(8.0, 12.0)),
            vis.weak_text_color(),
        );
    }
    let dir = vec2(a.cos(), -a.sin());
    match c.text("Style").as_str() {
        "Point" => {
            p.circle(center, radius * 0.72, vis.widgets.inactive.bg_fill, Stroke::new(1.0, vis.widgets.noninteractive.bg_stroke.color));
            p.circle_filled(center + dir * radius * 0.52, (radius * 0.09).max(2.5), yellow);
        }
        "Arc" => {}
        _ => {
            p.circle(center, radius * 0.72, vis.widgets.inactive.bg_fill, Stroke::new(1.0, vis.widgets.noninteractive.bg_stroke.color));
            p.line_segment([center + dir * radius * 0.25, center + dir * radius * 0.65], Stroke::new(2.5, yellow));
        }
    }
    let vy = if c.text("Style") == "Arc" { 0.0 } else { radius * 0.35 };
    p.text(
        center + vec2(0.0, vy),
        Align2::CENTER_CENTER,
        format!("{v:.dec$}"),
        FontId::proportional((radius * 0.32).clamp(9.0, 16.0)),
        vis.text_color(),
    );
    if !cap.is_empty() {
        p.text(pos2(rect.center().x, rect.max.y - 9.0), Align2::CENTER_CENTER, cap, FontId::proportional(12.5), vis.text_color());
    }
    if touched && (v - old).abs() > f64::EPSILON && !r.design {
        c.set("Position", Value::Float(v));
        r.emit(c, "OnChange", format!("{v:.dec$}"));
    }
}

fn led(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let on_col = c.color("OnColor").map(rgba).unwrap_or(Color32::from_rgb(90, 220, 110));
    let mut lit = c.bool("State", true);
    if lit && c.bool("Blink", false) && !r.design {
        let t = ui.input(|i| i.time);
        lit = (t * 2.0).fract() < 0.5;
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
    let d = rect.height().min(rect.width()).min(28.0);
    let center = pos2(rect.min.x + d / 2.0 + 1.0, rect.center().y);
    let p = ui.painter();
    if lit {
        p.circle_filled(center, d * 0.5, on_col.gamma_multiply(0.25));
        p.circle_filled(center, d * 0.36, on_col);
        p.circle_filled(center - vec2(d * 0.1, d * 0.1), d * 0.1, Color32::from_white_alpha(160));
    } else {
        p.circle(center, d * 0.36, on_col.gamma_multiply(0.18), Stroke::new(1.0, on_col.gamma_multiply(0.4)));
    }
    p.text(
        pos2(rect.min.x + d + 6.0, rect.center().y),
        Align2::LEFT_CENTER,
        c.text("Caption"),
        FontId::proportional(13.5),
        ui.visuals().text_color(),
    );
    if ui.interact(rect, ui.scope_id().with(("led", c.name.as_str())), Sense::click()).clicked() {
        r.emit(c, "OnClick", "");
    }
}
