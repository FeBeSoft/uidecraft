//! Icônes vectorielles dessinées par le code (aucune police ni émoji) : elles s'affichent
//! de la même façon sous Windows et Linux, à toutes les tailles. Utilisées par le ruban.

use eframe::egui::{Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2};

/// Couleurs d'une icône.
#[derive(Clone, Copy, Debug)]
pub struct IconStyle {
    /// Traits principaux.
    pub stroke: Color32,
    /// Remplissages d'accent (violet).
    pub accent: Color32,
    /// Second accent (jaune des poignées).
    pub highlight: Color32,
}

impl Default for IconStyle {
    fn default() -> Self {
        Self { stroke: Color32::from_rgb(221, 214, 254), accent: Color32::from_rgb(139, 92, 246), highlight: Color32::from_rgb(250, 204, 21) }
    }
}

impl IconStyle {
    /// Version estompée (commande désactivée).
    pub fn dimmed(self) -> Self {
        Self { stroke: self.stroke.gamma_multiply(0.4), accent: self.accent.gamma_multiply(0.4), highlight: self.highlight.gamma_multiply(0.4) }
    }
}

/// Noms d'icônes disponibles (pour la documentation et les tests).
pub const NAMES: &[&str] = &[
    "new",
    "open",
    "save",
    "save-as",
    "undo",
    "redo",
    "cut",
    "copy",
    "paste",
    "duplicate",
    "delete",
    "grid",
    "magnet",
    "play",
    "stop",
    "pause",
    "gear",
    "build",
    "project",
    "folder",
    "front",
    "back",
    "parent",
    "center-h",
    "center-v",
    "dock",
    "theme",
    "options",
    "plugin",
    "reload",
    "help",
    "info",
    "keyboard",
    "workspace",
    "window",
    "structure",
    "inspector",
    "palette",
    "messages",
    "recent",
    "exit",
    "home",
    "Label",
    "Button",
    "Edit",
    "Memo",
    "CheckBox",
    "RadioButton",
    "ComboBox",
    "ListBox",
    "TrackBar",
    "SpinEdit",
    "ProgressBar",
    "Image",
    "Hyperlink",
    "Separator",
    "Panel",
    "GroupBox",
    "ScrollBox",
    "PageControl",
    "TabSheet",
    "MainMenu",
    "ToolBar",
    "StatusBar",
    "Ribbon",
    "Canvas2D",
    "DRO",
    "JogPad",
    "GCodeConsole",
    "ToggleButton",
    "RadioGroup",
    "MenuButton",
    "LinkLabel",
    "IconButton",
    "SpeedButton",
    "LabeledEdit",
    "ColorButton",
    "DatePicker",
    "Shape",
    "Bevel",
    "Expander",
    "CheckListBox",
    "TreeView",
    "StringGrid",
    "Chart",
    "Timer",
    "Spinner",
    "Gauge",
    "Knob",
    "Led",
    "CodeEditor",
    "HexView",
    "OpenDialog",
    "SaveDialog",
    "SelectDirDialog",
    "MessageDialog",
    "PopupMenu",
    "Splitter",
];

/// Dessine l'icône `name` dans le carré `r`.
pub fn paint_icon(p: &Painter, r: Rect, name: &str, st: &IconStyle) {
    let s = r.width().min(r.height());
    let o = r.center() - Vec2::splat(s / 2.0);
    let pt = |x: f32, y: f32| -> Pos2 { o + vec2(x * s, y * s) };
    let rc = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(pt(x0, y0), pt(x1, y1));
    let w = (s / 15.0).max(1.1);
    let k = Stroke::new(w, st.stroke);
    let ka = Stroke::new(w, st.accent);
    let kh = Stroke::new(w * 1.2, st.highlight);
    let line = |a: (f32, f32), b: (f32, f32), k: Stroke| p.line_segment([pt(a.0, a.1), pt(b.0, b.1)], k);
    let poly = |pts: &[(f32, f32)], k: Stroke| p.add(Shape::line(pts.iter().map(|q| pt(q.0, q.1)).collect(), k));
    let closed = |pts: &[(f32, f32)], fill: Color32, k: Stroke| {
        p.add(Shape::convex_polygon(pts.iter().map(|q| pt(q.0, q.1)).collect(), fill, k));
    };
    let frame = |x0, y0, x1, y1, k: Stroke| p.rect_stroke(rc(x0, y0, x1, y1), s * 0.06, k, StrokeKind::Middle);
    let fill = |x0, y0, x1, y1, c: Color32| p.rect_filled(rc(x0, y0, x1, y1), s * 0.05, c);
    let circle = |x, y, rad: f32, k: Stroke| p.circle_stroke(pt(x, y), rad * s, k);
    let disc = |x, y, rad: f32, c: Color32| p.circle_filled(pt(x, y), rad * s, c);
    let text = |x, y, t: &str, size: f32, c: Color32| {
        p.text(pt(x, y), eframe::egui::Align2::CENTER_CENTER, t, FontId::proportional(size * s), c);
    };
    let arrow = |from: (f32, f32), to: (f32, f32), k: Stroke| {
        line(from, to, k);
        let d = vec2(to.0 - from.0, to.1 - from.1).normalized();
        let n = vec2(-d.y, d.x);
        let tip = pt(to.0, to.1);
        let a = tip - d * (0.16 * s) + n * (0.11 * s);
        let b = tip - d * (0.16 * s) - n * (0.11 * s);
        p.line_segment([tip, a], k);
        p.line_segment([tip, b], k);
    };
    let curve = |c: (f32, f32), rad: f32, a0: f32, a1: f32| -> Vec<(f32, f32)> {
        (0..=16)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f32 / 16.0;
                (c.0 + rad * a.cos(), c.1 + rad * a.sin())
            })
            .collect()
    };
    use std::f32::consts::PI;

    match name {
        // ---------------------------------------------------------------- fichiers
        "new" => {
            closed(&[(0.25, 0.1), (0.6, 0.1), (0.78, 0.28), (0.78, 0.9), (0.25, 0.9)], Color32::TRANSPARENT, k);
            poly(&[(0.6, 0.1), (0.6, 0.28), (0.78, 0.28)], k);
            line((0.58, 0.68), (0.9, 0.68), kh);
            line((0.74, 0.52), (0.74, 0.84), kh);
        }
        "open" | "folder" | "project" => {
            closed(&[(0.1, 0.25), (0.38, 0.25), (0.46, 0.33), (0.9, 0.33), (0.9, 0.82), (0.1, 0.82)], Color32::TRANSPARENT, k);
            closed(&[(0.1, 0.82), (0.22, 0.45), (0.98, 0.45), (0.9, 0.82)], st.accent.gamma_multiply(0.7), k);
            if name == "project" {
                disc(0.62, 0.64, 0.08, st.highlight);
            }
        }
        "save" | "save-as" => {
            frame(0.14, 0.14, 0.86, 0.86, k);
            fill(0.3, 0.14, 0.64, 0.38, st.accent);
            frame(0.28, 0.56, 0.72, 0.86, k);
            if name == "save-as" {
                line((0.62, 0.9), (0.92, 0.6), kh);
            }
        }
        "recent" => {
            circle(0.5, 0.5, 0.36, k);
            poly(&[(0.5, 0.26), (0.5, 0.5), (0.68, 0.6)], kh);
        }
        "exit" => {
            poly(&[(0.55, 0.15), (0.2, 0.15), (0.2, 0.85), (0.55, 0.85)], k);
            arrow((0.4, 0.5), (0.9, 0.5), ka);
        }
        "home" => {
            closed(&[(0.5, 0.15), (0.88, 0.48), (0.78, 0.48), (0.78, 0.85), (0.22, 0.85), (0.22, 0.48), (0.12, 0.48)], Color32::TRANSPARENT, k);
            fill(0.42, 0.6, 0.58, 0.85, st.accent);
        }
        // ---------------------------------------------------------------- édition
        "undo" | "redo" => {
            let m = if name == "undo" { 1.0 } else { -1.0 };
            let c = curve((0.5, 0.58), 0.28, PI, 2.0 * PI);
            let c: Vec<(f32, f32)> = c.iter().map(|q| (0.5 + (q.0 - 0.5) * m, q.1)).collect();
            poly(&c, k);
            let tip = (0.5 - 0.28 * m, 0.58);
            line(tip, (tip.0 - 0.12 * m, 0.44), k);
            line(tip, (tip.0 + 0.12 * m, 0.46), k);
        }
        "cut" => {
            circle(0.3, 0.74, 0.12, k);
            circle(0.7, 0.74, 0.12, k);
            line((0.36, 0.64), (0.72, 0.12), ka);
            line((0.64, 0.64), (0.28, 0.12), ka);
        }
        "copy" | "duplicate" => {
            frame(0.3, 0.12, 0.84, 0.66, k);
            p.rect(rc(0.16, 0.34, 0.66, 0.88), s * 0.06, st.accent.gamma_multiply(0.6), k, StrokeKind::Middle);
            if name == "duplicate" {
                line((0.32, 0.61), (0.5, 0.61), kh);
                line((0.41, 0.52), (0.41, 0.7), kh);
            }
        }
        "paste" => {
            frame(0.18, 0.18, 0.78, 0.9, k);
            fill(0.34, 0.1, 0.62, 0.26, st.accent);
            p.rect(rc(0.44, 0.42, 0.88, 0.94), s * 0.04, st.highlight.gamma_multiply(0.9), k, StrokeKind::Middle);
        }
        "delete" => {
            line((0.16, 0.24), (0.84, 0.24), k);
            frame(0.4, 0.12, 0.6, 0.24, k);
            closed(&[(0.24, 0.24), (0.76, 0.24), (0.7, 0.9), (0.3, 0.9)], Color32::TRANSPARENT, k);
            line((0.42, 0.38), (0.43, 0.78), ka);
            line((0.58, 0.38), (0.57, 0.78), ka);
        }
        // ---------------------------------------------------------------- disposition
        "grid" => {
            for i in 0..4 {
                for j in 0..4 {
                    disc(0.16 + i as f32 * 0.227, 0.16 + j as f32 * 0.227, 0.045, if (i + j) % 3 == 0 { st.accent } else { st.stroke });
                }
            }
        }
        "magnet" => {
            let c = curve((0.5, 0.42), 0.28, 0.0, PI);
            let mut pts = vec![(0.78, 0.12)];
            pts.extend(c.iter().copied());
            pts.push((0.22, 0.12));
            poly(&pts, Stroke::new(w * 2.2, st.accent));
            line((0.22, 0.12), (0.22, 0.26), Stroke::new(w * 2.2, st.highlight));
            line((0.78, 0.12), (0.78, 0.26), Stroke::new(w * 2.2, st.highlight));
        }
        "front" | "back" => {
            let (a, b) =
                if name == "front" { ((0.14, 0.14, 0.6, 0.6), (0.4, 0.4, 0.86, 0.86)) } else { ((0.4, 0.4, 0.86, 0.86), (0.14, 0.14, 0.6, 0.6)) };
            frame(a.0, a.1, a.2, a.3, k);
            p.rect(rc(b.0, b.1, b.2, b.3), s * 0.06, st.accent, k, StrokeKind::Middle);
        }
        "parent" => {
            frame(0.12, 0.12, 0.88, 0.88, k);
            p.rect(rc(0.42, 0.42, 0.78, 0.78), s * 0.04, st.accent.gamma_multiply(0.7), k, StrokeKind::Middle);
            arrow((0.5, 0.5), (0.22, 0.22), kh);
        }
        "center-h" => {
            line((0.5, 0.08), (0.5, 0.92), Stroke::new(w, st.highlight));
            p.rect(rc(0.22, 0.32, 0.78, 0.68), s * 0.05, st.accent, k, StrokeKind::Middle);
            line((0.06, 0.5), (0.18, 0.5), k);
            line((0.82, 0.5), (0.94, 0.5), k);
        }
        "center-v" => {
            line((0.08, 0.5), (0.92, 0.5), Stroke::new(w, st.highlight));
            p.rect(rc(0.32, 0.22, 0.68, 0.78), s * 0.05, st.accent, k, StrokeKind::Middle);
            line((0.5, 0.06), (0.5, 0.18), k);
            line((0.5, 0.82), (0.5, 0.94), k);
        }
        "dock" => {
            frame(0.1, 0.12, 0.9, 0.88, k);
            fill(0.1, 0.12, 0.9, 0.34, st.accent);
            fill(0.1, 0.34, 0.32, 0.88, st.accent.gamma_multiply(0.55));
        }
        "theme" => {
            circle(0.5, 0.5, 0.36, k);
            p.add(Shape::convex_polygon(
                curve((0.5, 0.5), 0.36, -PI / 2.0, PI / 2.0).iter().map(|q| pt(q.0, q.1)).collect(),
                st.accent,
                Stroke::NONE,
            ));
        }
        // ---------------------------------------------------------------- exécution
        "play" => closed(&[(0.28, 0.16), (0.84, 0.5), (0.28, 0.84)], st.accent, k),
        "stop" => {
            p.rect(rc(0.22, 0.22, 0.78, 0.78), s * 0.06, st.accent, k, StrokeKind::Middle);
        }
        "pause" => {
            fill(0.24, 0.18, 0.42, 0.82, st.accent);
            fill(0.58, 0.18, 0.76, 0.82, st.accent);
        }
        "gear" | "options" | "build" => {
            if name == "options" {
                for (i, y) in [0.25f32, 0.5, 0.75].iter().enumerate() {
                    line((0.12, *y), (0.88, *y), k);
                    let x = [0.66, 0.34, 0.56][i];
                    p.rect(Rect::from_center_size(pt(x, *y), Vec2::splat(0.16 * s)), s * 0.03, st.accent, k, StrokeKind::Middle);
                }
                return;
            }
            let (cx, cy, rad) = if name == "build" { (0.38, 0.4, 0.26) } else { (0.5, 0.5, 0.3) };
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                line(
                    (cx + rad * 0.8 * a.cos(), cy + rad * 0.8 * a.sin()),
                    (cx + rad * 1.25 * a.cos(), cy + rad * 1.25 * a.sin()),
                    Stroke::new(w * 1.8, st.stroke),
                );
            }
            circle(cx, cy, rad * 0.85, k);
            disc(cx, cy, rad * 0.35, st.accent);
            if name == "build" {
                closed(&[(0.58, 0.56), (0.94, 0.75), (0.58, 0.94)], st.highlight, Stroke::NONE);
            }
        }
        "plugin" => {
            p.rect(rc(0.16, 0.3, 0.72, 0.86), s * 0.05, st.accent.gamma_multiply(0.7), k, StrokeKind::Middle);
            circle(0.44, 0.22, 0.09, k);
            circle(0.8, 0.58, 0.09, k);
        }
        "reload" => {
            poly(&curve((0.5, 0.5), 0.32, -PI * 0.2, PI * 1.45), k);
            let a = -PI * 0.2;
            let tip = (0.5 + 0.32 * a.cos(), 0.5 + 0.32 * a.sin());
            line(tip, (tip.0 - 0.16, tip.1 - 0.02), ka);
            line(tip, (tip.0 + 0.02, tip.1 + 0.16), ka);
        }
        "help" | "info" => {
            p.circle(pt(0.5, 0.5), 0.38 * s, st.accent.gamma_multiply(0.6), k);
            text(0.5, 0.52, if name == "help" { "?" } else { "i" }, 0.5, st.stroke);
        }
        "keyboard" => {
            frame(0.08, 0.26, 0.92, 0.76, k);
            for j in 0..2 {
                for i in 0..5 {
                    fill(0.16 + i as f32 * 0.14, 0.34 + j as f32 * 0.14, 0.24 + i as f32 * 0.14, 0.42 + j as f32 * 0.14, st.stroke);
                }
            }
            fill(0.28, 0.62, 0.72, 0.68, st.accent);
        }
        // ---------------------------------------------------------------- outils de l'IDE
        "workspace" => {
            frame(0.08, 0.14, 0.92, 0.86, k);
            fill(0.08, 0.14, 0.92, 0.26, st.accent);
            fill(0.12, 0.3, 0.3, 0.82, st.accent.gamma_multiply(0.55));
            fill(0.7, 0.3, 0.88, 0.82, st.accent.gamma_multiply(0.55));
            fill(0.34, 0.68, 0.66, 0.82, st.highlight.gamma_multiply(0.8));
        }
        "window" => {
            frame(0.08, 0.2, 0.68, 0.72, k);
            p.rect(rc(0.34, 0.36, 0.92, 0.88), s * 0.05, st.accent.gamma_multiply(0.7), k, StrokeKind::Middle);
        }
        "structure" => {
            fill(0.12, 0.12, 0.32, 0.26, st.accent);
            poly(&[(0.22, 0.26), (0.22, 0.8), (0.42, 0.8)], k);
            line((0.22, 0.52), (0.42, 0.52), k);
            fill(0.44, 0.45, 0.88, 0.59, st.stroke);
            fill(0.44, 0.73, 0.88, 0.87, st.stroke);
        }
        "inspector" => {
            frame(0.12, 0.1, 0.88, 0.9, k);
            line((0.42, 0.1), (0.42, 0.9), k);
            for y in [0.3f32, 0.5, 0.7] {
                line((0.12, y), (0.88, y), k);
            }
            fill(0.46, 0.34, 0.84, 0.46, st.accent);
        }
        "palette" | "Ribbon" => {
            if name == "Ribbon" {
                frame(0.06, 0.18, 0.94, 0.82, k);
                fill(0.1, 0.22, 0.3, 0.32, st.accent);
                line((0.06, 0.36), (0.94, 0.36), k);
                fill(0.12, 0.44, 0.3, 0.7, st.stroke);
                fill(0.38, 0.44, 0.56, 0.7, st.accent);
                line((0.64, 0.42), (0.64, 0.76), k);
                fill(0.7, 0.44, 0.88, 0.52, st.stroke);
                fill(0.7, 0.6, 0.88, 0.68, st.stroke);
                return;
            }
            for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)] {
                let x = 0.14 + i as f32 * 0.4;
                let y = 0.1 + j as f32 * 0.3;
                let c = if (i, j) == (1, 1) {
                    st.highlight
                } else if (i + j) % 2 == 0 {
                    st.accent
                } else {
                    st.stroke
                };
                fill(x, y, x + 0.32, y + 0.22, c);
            }
        }
        "messages" => {
            frame(0.08, 0.16, 0.92, 0.84, k);
            line((0.18, 0.34), (0.7, 0.34), k);
            line((0.18, 0.5), (0.82, 0.5), ka);
            line((0.18, 0.66), (0.56, 0.66), k);
        }
        // ---------------------------------------------------------------- composants
        "Label" => text(0.5, 0.52, "A", 0.75, st.stroke),
        "Button" => {
            p.rect(rc(0.08, 0.28, 0.92, 0.72), s * 0.12, st.accent.gamma_multiply(0.7), k, StrokeKind::Middle);
            line((0.32, 0.5), (0.68, 0.5), k);
        }
        "Edit" => {
            frame(0.06, 0.3, 0.94, 0.7, k);
            line((0.2, 0.4), (0.2, 0.6), kh);
        }
        "Memo" => {
            frame(0.12, 0.1, 0.88, 0.9, k);
            for (y, x1) in [(0.3, 0.76), (0.48, 0.7), (0.66, 0.52)] {
                line((0.24, y), (x1, y), k);
            }
        }
        "CheckBox" => {
            frame(0.16, 0.16, 0.84, 0.84, k);
            poly(&[(0.3, 0.5), (0.45, 0.66), (0.72, 0.34)], Stroke::new(w * 1.6, st.accent));
        }
        "RadioButton" => {
            circle(0.5, 0.5, 0.34, k);
            disc(0.5, 0.5, 0.17, st.accent);
        }
        "ComboBox" => {
            frame(0.06, 0.3, 0.94, 0.7, k);
            line((0.7, 0.3), (0.7, 0.7), k);
            closed(&[(0.76, 0.44), (0.88, 0.44), (0.82, 0.56)], st.accent, Stroke::NONE);
        }
        "ListBox" => {
            frame(0.12, 0.1, 0.88, 0.9, k);
            fill(0.16, 0.38, 0.84, 0.56, st.accent);
            line((0.22, 0.26), (0.7, 0.26), k);
            line((0.22, 0.72), (0.62, 0.72), k);
        }
        "TrackBar" => {
            line((0.08, 0.5), (0.92, 0.5), Stroke::new(w * 1.4, st.stroke));
            line((0.08, 0.5), (0.56, 0.5), Stroke::new(w * 1.4, st.accent));
            p.rect(Rect::from_center_size(pt(0.56, 0.5), vec2(0.16 * s, 0.34 * s)), s * 0.04, st.highlight, Stroke::NONE, StrokeKind::Middle);
        }
        "SpinEdit" => {
            frame(0.06, 0.28, 0.94, 0.72, k);
            line((0.66, 0.28), (0.66, 0.72), k);
            closed(&[(0.72, 0.46), (0.88, 0.46), (0.8, 0.34)], st.accent, Stroke::NONE);
            closed(&[(0.72, 0.54), (0.88, 0.54), (0.8, 0.66)], st.accent, Stroke::NONE);
            line((0.18, 0.5), (0.48, 0.5), k);
        }
        "ProgressBar" => {
            frame(0.06, 0.36, 0.94, 0.64, k);
            fill(0.08, 0.38, 0.6, 0.62, st.accent);
        }
        "Image" => {
            frame(0.08, 0.16, 0.92, 0.84, k);
            closed(&[(0.12, 0.8), (0.4, 0.44), (0.62, 0.8)], st.accent, Stroke::NONE);
            closed(&[(0.46, 0.8), (0.66, 0.56), (0.88, 0.8)], st.accent.gamma_multiply(0.6), Stroke::NONE);
            disc(0.7, 0.34, 0.08, st.highlight);
        }
        "Hyperlink" => {
            p.rect(Rect::from_center_size(pt(0.36, 0.56), vec2(0.4 * s, 0.24 * s)), s * 0.12, Color32::TRANSPARENT, k, StrokeKind::Middle);
            p.rect(Rect::from_center_size(pt(0.64, 0.44), vec2(0.4 * s, 0.24 * s)), s * 0.12, Color32::TRANSPARENT, ka, StrokeKind::Middle);
        }
        "Separator" => {
            line((0.08, 0.5), (0.92, 0.5), Stroke::new(w * 1.4, st.stroke));
            line((0.08, 0.3), (0.92, 0.3), Stroke::new(w * 0.6, st.stroke.gamma_multiply(0.4)));
            line((0.08, 0.7), (0.92, 0.7), Stroke::new(w * 0.6, st.stroke.gamma_multiply(0.4)));
        }
        "Panel" => {
            p.rect(rc(0.08, 0.14, 0.92, 0.86), s * 0.06, st.accent.gamma_multiply(0.35), k, StrokeKind::Middle);
            frame(0.24, 0.32, 0.76, 0.68, ka);
        }
        "GroupBox" => {
            poly(&[(0.26, 0.24), (0.1, 0.24), (0.1, 0.86), (0.9, 0.86), (0.9, 0.24), (0.66, 0.24)], k);
            fill(0.3, 0.19, 0.62, 0.29, st.accent);
        }
        "ScrollBox" => {
            frame(0.08, 0.1, 0.92, 0.9, k);
            line((0.76, 0.1), (0.76, 0.9), k);
            fill(0.79, 0.24, 0.89, 0.5, st.accent);
        }
        "PageControl" | "TabSheet" => {
            frame(0.08, 0.32, 0.92, 0.88, k);
            p.rect(rc(0.08, 0.14, 0.4, 0.32), s * 0.04, st.accent, k, StrokeKind::Middle);
            if name == "PageControl" {
                frame(0.42, 0.18, 0.72, 0.32, k);
            }
        }
        "MainMenu" => {
            frame(0.06, 0.14, 0.94, 0.3, k);
            for x in [0.12f32, 0.38, 0.64] {
                line((x, 0.22), (x + 0.18, 0.22), k);
            }
            p.rect(rc(0.12, 0.3, 0.52, 0.82), s * 0.04, st.accent.gamma_multiply(0.6), k, StrokeKind::Middle);
            line((0.18, 0.46), (0.44, 0.46), k);
            line((0.18, 0.62), (0.4, 0.62), k);
        }
        "ToolBar" => {
            frame(0.06, 0.3, 0.94, 0.7, k);
            for (i, c) in [st.accent, st.stroke, st.highlight].iter().enumerate() {
                let x = 0.14 + i as f32 * 0.26;
                fill(x, 0.38, x + 0.18, 0.62, *c);
            }
        }
        "StatusBar" => {
            frame(0.06, 0.14, 0.94, 0.86, k);
            fill(0.06, 0.68, 0.94, 0.86, st.accent);
            line((0.4, 0.7), (0.4, 0.84), k);
        }
        "Canvas2D" => {
            frame(0.08, 0.08, 0.92, 0.92, k);
            line((0.18, 0.82), (0.86, 0.82), Stroke::new(w, Color32::from_rgb(230, 90, 90)));
            line((0.18, 0.82), (0.18, 0.14), Stroke::new(w, Color32::from_rgb(90, 210, 110)));
            poly(&[(0.24, 0.7), (0.42, 0.36), (0.6, 0.56), (0.8, 0.22)], Stroke::new(w * 1.2, st.highlight));
        }
        "DRO" => {
            p.rect(rc(0.06, 0.1, 0.94, 0.9), s * 0.06, Color32::from_rgb(16, 14, 24), k, StrokeKind::Middle);
            for (y, c) in [(0.3, Color32::from_rgb(230, 90, 90)), (0.5, Color32::from_rgb(90, 210, 110)), (0.7, Color32::from_rgb(90, 150, 240))] {
                disc(0.2, y, 0.05, c);
                line((0.36, y), (0.84, y), Stroke::new(w, Color32::from_rgb(170, 255, 190)));
            }
        }
        "JogPad" => {
            arrow((0.5, 0.42), (0.5, 0.08), k);
            arrow((0.5, 0.58), (0.5, 0.92), k);
            arrow((0.42, 0.5), (0.08, 0.5), k);
            arrow((0.58, 0.5), (0.92, 0.5), k);
            disc(0.5, 0.5, 0.08, st.highlight);
        }
        "GCodeConsole" => {
            p.rect(rc(0.06, 0.12, 0.94, 0.88), s * 0.06, Color32::from_rgb(14, 12, 20), k, StrokeKind::Middle);
            poly(&[(0.2, 0.36), (0.36, 0.5), (0.2, 0.64)], Stroke::new(w * 1.3, Color32::from_rgb(170, 255, 190)));
            line((0.44, 0.66), (0.7, 0.66), Stroke::new(w * 1.3, st.highlight));
        }
        "ToggleButton" => {
            p.rect(rc(0.06, 0.28, 0.94, 0.72), s * 0.12, st.accent.gamma_multiply(0.35), k, StrokeKind::Middle);
            p.rect(rc(0.1, 0.32, 0.5, 0.68), s * 0.1, st.accent, Stroke::NONE, StrokeKind::Middle);
            line((0.62, 0.5), (0.84, 0.5), k);
        }
        "RadioGroup" => {
            poly(&[(0.22, 0.14), (0.08, 0.14), (0.08, 0.92), (0.92, 0.92), (0.92, 0.14), (0.6, 0.14)], k);
            for (i, y) in [0.38f32, 0.62, 0.84].iter().enumerate() {
                circle(0.24, *y - 0.04, 0.08, k);
                if i == 0 {
                    disc(0.24, *y - 0.04, 0.04, st.accent);
                }
                line((0.4, *y - 0.04), (0.78, *y - 0.04), k);
            }
        }
        "MenuButton" => {
            p.rect(rc(0.06, 0.12, 0.94, 0.42), s * 0.08, st.accent.gamma_multiply(0.6), k, StrokeKind::Middle);
            closed(&[(0.72, 0.22), (0.86, 0.22), (0.79, 0.32)], st.stroke, Stroke::NONE);
            frame(0.3, 0.48, 0.94, 0.92, k);
            line((0.38, 0.62), (0.8, 0.62), k);
            line((0.38, 0.78), (0.7, 0.78), ka);
        }
        "LinkLabel" => {
            text(0.36, 0.46, "a", 0.6, st.accent);
            line((0.14, 0.74), (0.86, 0.74), ka);
            arrow((0.6, 0.5), (0.9, 0.2), kh);
        }
        "IconButton" => {
            p.rect(rc(0.04, 0.24, 0.96, 0.76), s * 0.12, st.accent.gamma_multiply(0.5), k, StrokeKind::Middle);
            disc(0.26, 0.5, 0.12, st.highlight);
            line((0.46, 0.5), (0.82, 0.5), k);
        }
        "SpeedButton" => {
            p.rect(rc(0.16, 0.16, 0.84, 0.84), s * 0.1, st.accent.gamma_multiply(0.35), ka, StrokeKind::Middle);
            closed(&[(0.38, 0.32), (0.68, 0.5), (0.38, 0.68)], st.highlight, Stroke::NONE);
        }
        "LabeledEdit" => {
            text(0.18, 0.5, "A", 0.4, st.stroke);
            frame(0.36, 0.32, 0.96, 0.68, k);
            line((0.46, 0.42), (0.46, 0.58), kh);
        }
        "ColorButton" => {
            frame(0.08, 0.2, 0.92, 0.8, k);
            fill(0.14, 0.26, 0.38, 0.74, Color32::from_rgb(230, 90, 90));
            fill(0.38, 0.26, 0.62, 0.74, Color32::from_rgb(90, 210, 110));
            fill(0.62, 0.26, 0.86, 0.74, Color32::from_rgb(90, 150, 240));
        }
        "DatePicker" => {
            frame(0.1, 0.18, 0.9, 0.9, k);
            fill(0.1, 0.18, 0.9, 0.36, st.accent);
            line((0.3, 0.1), (0.3, 0.26), kh);
            line((0.7, 0.1), (0.7, 0.26), kh);
            for i in 0..3 {
                for j in 0..2 {
                    disc(0.3 + i as f32 * 0.2, 0.52 + j as f32 * 0.2, 0.05, if i == 1 && j == 1 { st.highlight } else { st.stroke });
                }
            }
        }
        "Shape" => {
            p.rect(rc(0.08, 0.36, 0.5, 0.86), 0.0, st.accent.gamma_multiply(0.6), k, StrokeKind::Middle);
            p.circle(pt(0.64, 0.36), 0.24 * s, st.highlight.gamma_multiply(0.7), k);
        }
        "Bevel" => {
            line((0.12, 0.12), (0.88, 0.12), Stroke::new(w, Color32::from_black_alpha(200)));
            line((0.12, 0.12), (0.12, 0.88), Stroke::new(w, Color32::from_black_alpha(200)));
            line((0.88, 0.12), (0.88, 0.88), k);
            line((0.12, 0.88), (0.88, 0.88), k);
            line((0.24, 0.5), (0.76, 0.5), ka);
        }
        "Expander" => {
            frame(0.08, 0.1, 0.92, 0.9, k);
            fill(0.08, 0.1, 0.92, 0.32, st.accent.gamma_multiply(0.6));
            closed(&[(0.16, 0.16), (0.3, 0.16), (0.23, 0.26)], st.stroke, Stroke::NONE);
            line((0.2, 0.5), (0.7, 0.5), k);
            line((0.2, 0.7), (0.56, 0.7), k);
        }
        "CheckListBox" => {
            frame(0.08, 0.08, 0.92, 0.92, k);
            for (i, y) in [0.28f32, 0.5, 0.72].iter().enumerate() {
                frame(0.16, *y - 0.07, 0.3, *y + 0.07, k);
                if i != 1 {
                    poly(&[(0.18, *y), (0.22, *y + 0.04), (0.29, *y - 0.05)], ka);
                }
                line((0.38, *y), (0.82, *y), k);
            }
        }
        "TreeView" => {
            fill(0.1, 0.1, 0.32, 0.26, st.accent);
            line((0.2, 0.26), (0.2, 0.78), k);
            line((0.2, 0.5), (0.38, 0.5), k);
            line((0.2, 0.78), (0.38, 0.78), k);
            fill(0.38, 0.42, 0.62, 0.58, st.stroke);
            fill(0.38, 0.7, 0.62, 0.86, st.highlight);
            line((0.5, 0.58), (0.5, 0.62), k);
        }
        "StringGrid" => {
            frame(0.06, 0.1, 0.94, 0.9, k);
            fill(0.06, 0.1, 0.94, 0.3, st.accent.gamma_multiply(0.7));
            for y in [0.3f32, 0.5, 0.7] {
                line((0.06, y), (0.94, y), k);
            }
            for x in [0.36f32, 0.65] {
                line((x, 0.1), (x, 0.9), k);
            }
        }
        "Chart" => {
            line((0.12, 0.1), (0.12, 0.88), k);
            line((0.12, 0.88), (0.92, 0.88), k);
            fill(0.2, 0.6, 0.32, 0.88, st.accent.gamma_multiply(0.6));
            fill(0.42, 0.4, 0.54, 0.88, st.accent.gamma_multiply(0.6));
            fill(0.64, 0.5, 0.76, 0.88, st.accent.gamma_multiply(0.6));
            poly(&[(0.2, 0.5), (0.46, 0.24), (0.7, 0.4), (0.9, 0.14)], kh);
        }
        "Timer" => {
            circle(0.5, 0.54, 0.34, k);
            fill(0.42, 0.06, 0.58, 0.14, st.accent);
            line((0.5, 0.54), (0.5, 0.32), kh);
            line((0.5, 0.54), (0.66, 0.62), ka);
        }
        "Spinner" => {
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                let c = st.accent.gamma_multiply(0.25 + 0.75 * i as f32 / 7.0);
                line((0.5 + 0.2 * a.cos(), 0.5 + 0.2 * a.sin()), (0.5 + 0.38 * a.cos(), 0.5 + 0.38 * a.sin()), Stroke::new(w * 1.4, c));
            }
        }
        "Gauge" => {
            poly(&curve((0.5, 0.62), 0.38, PI * 0.85, PI * 1.6), Stroke::new(w * 1.8, st.accent));
            poly(&curve((0.5, 0.62), 0.38, PI * 1.6, PI * 2.15), Stroke::new(w * 1.8, Color32::from_rgb(230, 80, 80)));
            line((0.5, 0.62), (0.68, 0.36), kh);
            disc(0.5, 0.62, 0.06, st.stroke);
        }
        "Knob" => {
            poly(&curve((0.5, 0.5), 0.4, PI * 0.75, PI * 2.25), Stroke::new(w, st.stroke.gamma_multiply(0.5)));
            poly(&curve((0.5, 0.5), 0.4, PI * 0.75, PI * 1.6), Stroke::new(w * 1.4, st.accent));
            p.circle(pt(0.5, 0.5), 0.26 * s, st.accent.gamma_multiply(0.3), k);
            line((0.5, 0.5), (0.4, 0.3), kh);
        }
        "Led" => {
            disc(0.36, 0.5, 0.26, Color32::from_rgb(90, 220, 110).gamma_multiply(0.3));
            disc(0.36, 0.5, 0.17, Color32::from_rgb(90, 220, 110));
            disc(0.31, 0.45, 0.05, Color32::from_white_alpha(170));
            line((0.7, 0.5), (0.92, 0.5), k);
        }
        "CodeEditor" => {
            frame(0.06, 0.1, 0.94, 0.9, k);
            line((0.24, 0.1), (0.24, 0.9), Stroke::new(w * 0.7, st.stroke.gamma_multiply(0.5)));
            line((0.32, 0.3), (0.5, 0.3), ka);
            line((0.54, 0.3), (0.82, 0.3), Stroke::new(w, Color32::from_rgb(240, 110, 110)));
            fill(0.26, 0.42, 0.94, 0.58, st.highlight.gamma_multiply(0.35));
            line((0.32, 0.5), (0.7, 0.5), k);
            line((0.32, 0.7), (0.6, 0.7), Stroke::new(w, Color32::from_rgb(110, 220, 130)));
        }
        "HexView" => {
            frame(0.06, 0.1, 0.94, 0.9, k);
            text(0.32, 0.36, "0F", 0.26, st.accent);
            text(0.68, 0.36, "A7", 0.26, st.stroke);
            text(0.32, 0.66, "3C", 0.26, st.stroke);
            text(0.68, 0.66, "FF", 0.26, st.highlight);
        }
        "OpenDialog" | "SaveDialog" | "SelectDirDialog" => {
            frame(0.06, 0.12, 0.94, 0.88, k);
            fill(0.06, 0.12, 0.94, 0.28, st.accent);
            closed(
                &[(0.18, 0.4), (0.36, 0.4), (0.42, 0.46), (0.66, 0.46), (0.66, 0.76), (0.18, 0.76)],
                st.highlight.gamma_multiply(0.7),
                Stroke::NONE,
            );
            match name {
                "SaveDialog" => {
                    fill(0.72, 0.52, 0.88, 0.8, st.stroke);
                }
                "OpenDialog" => arrow((0.8, 0.8), (0.8, 0.44), ka),
                _ => {}
            }
        }
        "MessageDialog" => {
            p.rect(rc(0.06, 0.14, 0.94, 0.74), s * 0.12, st.accent.gamma_multiply(0.35), k, StrokeKind::Middle);
            closed(&[(0.24, 0.72), (0.4, 0.72), (0.22, 0.9)], st.accent.gamma_multiply(0.35), k);
            disc(0.26, 0.44, 0.1, Color32::from_rgb(59, 130, 246));
            line((0.44, 0.38), (0.82, 0.38), k);
            line((0.44, 0.52), (0.72, 0.52), k);
        }
        "PopupMenu" => {
            p.rect(rc(0.3, 0.2, 0.92, 0.9), s * 0.06, st.accent.gamma_multiply(0.35), k, StrokeKind::Middle);
            line((0.4, 0.36), (0.82, 0.36), k);
            line((0.4, 0.54), (0.76, 0.54), ka);
            line((0.4, 0.72), (0.7, 0.72), k);
            closed(
                &[(0.08, 0.06), (0.08, 0.42), (0.17, 0.33), (0.24, 0.46), (0.28, 0.44), (0.21, 0.31), (0.32, 0.31)],
                st.highlight,
                Stroke::new(w * 0.6, Color32::BLACK),
            );
        }
        "Splitter" => {
            fill(0.06, 0.1, 0.4, 0.9, st.accent.gamma_multiply(0.45));
            frame(0.6, 0.1, 0.94, 0.9, k);
            line((0.5, 0.1), (0.5, 0.9), Stroke::new(w * 1.2, st.highlight));
            arrow((0.5, 0.5), (0.3, 0.5), k);
            arrow((0.5, 0.5), (0.7, 0.5), k);
        }
        _ => {
            p.rect(rc(0.12, 0.12, 0.88, 0.88), s * 0.15, st.accent.gamma_multiply(0.5), k, StrokeKind::Middle);
            text(0.5, 0.52, "?", 0.5, st.stroke);
        }
    }
}

/// Libellé sélectionnable précédé d'une icône dessinée (palette, arborescence...).
pub fn icon_label(ui: &mut eframe::egui::Ui, selected: bool, icon: &str, text: impl Into<eframe::egui::WidgetText>) -> eframe::egui::Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), eframe::egui::Sense::hover());
        let mut st = IconStyle::default();
        if !ui.visuals().dark_mode {
            st.stroke = Color32::from_rgb(76, 29, 149);
        }
        paint_icon(ui.painter(), r, icon, &st);
        ui.selectable_label(selected, text)
    })
    .inner
}
