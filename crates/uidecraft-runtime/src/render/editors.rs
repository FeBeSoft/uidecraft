//! Éditeurs : CodeEditor (G-code, Rust, texte) et HexView (mémoire, puce, binaire).
//! Inspirés d'egui_code_editor et d'egui_memory_editor (licence MIT), réécrits pour egui 0.37.

use super::{Renderer, child_ui};
use crate::model::{Component, Value};
use eframe::egui::{self, Align2, Color32, FontId, Galley, Layout, Rect, Sense, Stroke, StrokeKind, TextFormat, Ui, pos2, text::LayoutJob, vec2};
use std::sync::Arc;

// ------------------------------------------------------------------ coloration

struct Palette {
    text: Color32,
    comment: Color32,
    gword: Color32,
    mword: Color32,
    axis: [Color32; 3],
    feed: Color32,
    number: Color32,
    keyword: Color32,
    string: Color32,
    lineno: Color32,
}

fn palette(ui: &Ui) -> Palette {
    if ui.visuals().dark_mode {
        Palette {
            text: Color32::from_rgb(221, 214, 254),
            comment: Color32::from_rgb(120, 116, 140),
            gword: Color32::from_rgb(167, 139, 250),
            mword: Color32::from_rgb(250, 204, 21),
            axis: [Color32::from_rgb(240, 110, 110), Color32::from_rgb(110, 220, 130), Color32::from_rgb(110, 170, 250)],
            feed: Color32::from_rgb(244, 160, 90),
            number: Color32::from_rgb(170, 255, 190),
            keyword: Color32::from_rgb(196, 130, 255),
            string: Color32::from_rgb(160, 230, 160),
            lineno: Color32::from_rgb(110, 104, 140),
        }
    } else {
        Palette {
            text: Color32::from_rgb(40, 30, 70),
            comment: Color32::from_rgb(130, 130, 140),
            gword: Color32::from_rgb(109, 40, 217),
            mword: Color32::from_rgb(170, 110, 0),
            axis: [Color32::from_rgb(200, 40, 40), Color32::from_rgb(20, 140, 50), Color32::from_rgb(30, 90, 200)],
            feed: Color32::from_rgb(190, 90, 20),
            number: Color32::from_rgb(20, 120, 70),
            keyword: Color32::from_rgb(130, 30, 200),
            string: Color32::from_rgb(30, 130, 40),
            lineno: Color32::from_rgb(150, 140, 170),
        }
    }
}

fn push(job: &mut LayoutJob, s: &str, font: &FontId, col: Color32) {
    if !s.is_empty() {
        job.append(s, 0.0, TextFormat::simple(font.clone(), col));
    }
}

/// Couleur d'un mot G-code (lettre + nombre).
fn gcode_color(p: &Palette, word: &str) -> Color32 {
    match word.chars().next().map(|c| c.to_ascii_uppercase()) {
        Some('G') => p.gword,
        Some('M') | Some('T') => p.mword,
        Some('X') | Some('A') => p.axis[0],
        Some('Y') | Some('B') => p.axis[1],
        Some('Z') | Some('C') => p.axis[2],
        Some('F') | Some('S') => p.feed,
        Some('N') => p.lineno,
        Some('I') | Some('J') | Some('K') | Some('R') | Some('P') | Some('Q') => p.number,
        Some('$') => p.mword,
        _ => p.text,
    }
}

fn highlight_gcode(job: &mut LayoutJob, text: &str, font: &FontId, p: &Palette) {
    for (li, line) in text.split('\n').enumerate() {
        if li > 0 {
            push(job, "\n", font, p.text);
        }
        let mut rest = line;
        while !rest.is_empty() {
            let c = rest.chars().next().unwrap_or(' ');
            if c == ';' {
                push(job, rest, font, p.comment);
                break;
            }
            if c == '(' {
                let end = rest.find(')').map_or(rest.len(), |i| i + 1);
                push(job, &rest[..end], font, p.comment);
                rest = &rest[end..];
                continue;
            }
            if c.is_ascii_alphabetic() || c == '$' {
                // lettre + valeur numérique
                let end = rest[c.len_utf8()..]
                    .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+'))
                    .map_or(rest.len(), |i| i + c.len_utf8());
                push(job, &rest[..end], font, gcode_color(p, &rest[..end]));
                rest = &rest[end..];
                continue;
            }
            let end = rest.find(|ch: char| ch.is_ascii_alphabetic() || ch == ';' || ch == '(' || ch == '$').unwrap_or(rest.len()).max(c.len_utf8());
            push(job, &rest[..end], font, p.text);
            rest = &rest[end..];
        }
    }
}

const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let",
    "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe",
    "use", "where", "while",
];

fn highlight_rust(job: &mut LayoutJob, text: &str, font: &FontId, p: &Palette) {
    let mut rest = text;
    while !rest.is_empty() {
        let c = rest.chars().next().unwrap_or(' ');
        if rest.starts_with("//") {
            let end = rest.find('\n').unwrap_or(rest.len());
            push(job, &rest[..end], font, p.comment);
            rest = &rest[end..];
        } else if c == '"' {
            let mut end = rest.len();
            let mut esc = false;
            for (i, ch) in rest.char_indices().skip(1) {
                if esc {
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == '"' {
                    end = i + 1;
                    break;
                }
            }
            push(job, &rest[..end], font, p.string);
            rest = &rest[end..];
        } else if c.is_alphabetic() || c == '_' {
            let end = rest.find(|ch: char| !(ch.is_alphanumeric() || ch == '_')).unwrap_or(rest.len());
            let w = &rest[..end];
            let col = if RUST_KEYWORDS.contains(&w) {
                p.keyword
            } else if w.chars().next().is_some_and(char::is_uppercase) {
                p.mword
            } else if rest[end..].starts_with('(') || rest[end..].starts_with('!') {
                p.gword
            } else {
                p.text
            };
            push(job, w, font, col);
            rest = &rest[end..];
        } else if c.is_ascii_digit() {
            let end = rest.find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '.' || ch == '_')).unwrap_or(rest.len());
            push(job, &rest[..end], font, p.number);
            rest = &rest[end..];
        } else {
            let end = rest.find(|ch: char| ch.is_alphanumeric() || ch == '_' || ch == '"' || ch == '/').unwrap_or(rest.len()).max(c.len_utf8());
            push(job, &rest[..end], font, p.text);
            rest = &rest[end..];
        }
    }
}

fn layout_code(ui: &Ui, text: &str, lang: &str, font: &FontId) -> Arc<Galley> {
    let p = palette(ui);
    let mut job = LayoutJob::default();
    match lang {
        "G-code" => highlight_gcode(&mut job, text, font, &p),
        "Rust" => highlight_rust(&mut job, text, font, &p),
        _ => push(&mut job, text, font, p.text),
    }
    job.wrap.max_width = f32::INFINITY;
    ui.painter().layout_job(job)
}

// ------------------------------------------------------------------ CodeEditor

pub(super) fn code_editor(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let v = ui.visuals();
    ui.painter().rect_filled(rect, 3, v.extreme_bg_color);
    ui.painter().rect_stroke(rect, 3, v.widgets.noninteractive.bg_stroke, StrokeKind::Inside);
    let lang = c.text("Language");
    let font = FontId::monospace(c.f64("FontSize", 13.0).clamp(6.0, 40.0) as f32);
    let numbers = c.bool("LineNumbers", true);
    let read_only = c.bool("ReadOnly", false) || r.design;
    let current = c.i64("HighlightLine", 0);
    let mut text = c.text("Text");
    let n_lines = text.split('\n').count().max(1);
    let row_h = ui.fonts_mut(|f| f.row_height(&font));
    let gutter_w = if numbers { ui.fonts_mut(|f| f.glyph_width(&font, '0')) * (n_lines.to_string().len().max(2) as f32) + 14.0 } else { 0.0 };
    let pal = palette(ui);

    let mut changed = false;
    let mut line_click = None;
    let mut sub = child_ui(ui, c, rect.shrink(2.0), Layout::top_down(egui::Align::Min));
    let mut scroll = egui::ScrollArea::both().id_salt(("code", c.name.as_str())).auto_shrink(false);
    // suivre la ligne en cours d'envoi
    let follow_id = sub.scope_id().with(("code-suivi", c.name.as_str()));
    if current > 0 && sub.data_mut(|d| d.get_temp::<i64>(follow_id)) != Some(current) {
        sub.data_mut(|d| d.insert_temp(follow_id, current));
        scroll = scroll.vertical_scroll_offset(((current - 1) as f32 * row_h - rect.height() / 3.0).max(0.0));
    }
    scroll.show(&mut sub, |ui| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if numbers {
                let (g, resp) = ui.allocate_exact_size(vec2(gutter_w, row_h * n_lines as f32 + 4.0), Sense::click());
                for i in 0..n_lines {
                    let y = g.min.y + 2.0 + i as f32 * row_h;
                    let col = if i as i64 + 1 == current { pal.mword } else { pal.lineno };
                    ui.painter().text(pos2(g.max.x - 8.0, y), Align2::RIGHT_TOP, (i + 1).to_string(), font.clone(), col);
                }
                ui.painter().vline(g.max.x - 3.0, g.y_range(), Stroke::new(1.0, pal.lineno.gamma_multiply(0.4)));
                if resp.clicked()
                    && let Some(pos) = resp.interact_pointer_pos()
                {
                    line_click = Some(((pos.y - g.min.y - 2.0) / row_h).floor() as i64 + 1);
                }
            }
            let mut layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, _w: f32| layout_code(ui, buf.as_str(), &lang, &font);
            let out = egui::TextEdit::multiline(&mut text)
                .font(font.clone())
                .code_editor()
                .interactive(!read_only)
                .frame(egui::Frame::NONE)
                .desired_width(f32::INFINITY)
                .desired_rows(n_lines)
                .lock_focus(true)
                .layouter(&mut layouter)
                .show(ui);
            changed = out.response.response.changed();
            if current > 0
                && let Some(row) = out.galley.rows.get((current - 1) as usize)
            {
                let rr = row.rect().translate(out.galley_pos.to_vec2());
                let band = Rect::from_min_max(
                    pos2(out.galley_pos.x - 2.0, rr.min.y),
                    pos2(out.galley_pos.x + ui.clip_rect().width().max(rr.width()), rr.max.y),
                );
                ui.painter().rect_filled(band, 2, pal.mword.gamma_multiply(0.12));
            }
        });
    });
    if changed && !r.design {
        c.set("Text", Value::Text(text.clone()));
        r.emit(c, "OnChange", text);
    }
    if let Some(l) = line_click.filter(|l| *l >= 1 && *l as usize <= n_lines) {
        r.emit(c, "OnLineClick", l.to_string());
    }
}

// ------------------------------------------------------------------ HexView

/// Octets décrits en hexadécimal (« 4D 5A 90 », séparateurs libres).
pub fn parse_hex(s: &str) -> Vec<u8> {
    s.split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .filter(|t| !t.is_empty())
        .filter_map(|t| u8::from_str_radix(t.trim_start_matches("0x"), 16).ok())
        .collect()
}

pub fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 3);
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 {
            s.push(if i % 16 == 0 { '\n' } else { ' ' });
        }
        s.push_str(&format!("{b:02X}"));
    }
    s
}

pub(super) fn hex_view(ui: &mut Ui, c: &mut Component, rect: Rect, r: &mut Renderer) {
    let v = ui.visuals();
    ui.painter().rect_filled(rect, 3, v.extreme_bg_color);
    ui.painter().rect_stroke(rect, 3, v.widgets.noninteractive.bg_stroke, StrokeKind::Inside);
    let mut data = parse_hex(&c.text("Data"));
    let per = c.i64("BytesPerRow", 16).clamp(1, 64) as usize;
    let base = c.i64("BaseAddress", 0).max(0) as usize;
    let editable = c.bool("Editable", false) && !r.design;
    let ascii = c.bool("ShowAscii", true);
    let mut sel = c.i64("Selected", -1);
    let font = FontId::monospace(13.0);
    let cw = ui.fonts_mut(|f| f.glyph_width(&font, '0'));
    let row_h = ui.fonts_mut(|f| f.row_height(&font)) + 2.0;
    let addr_digits = format!("{:X}", base + data.len()).len().max(4);
    let pal = palette(ui);
    let rows = data.len().div_ceil(per).max(1);
    let x_hex = (addr_digits as f32 + 2.0) * cw;
    let x_ascii = x_hex + per as f32 * 3.0 * cw + cw;

    // saisie d'un demi-octet (le premier chiffre tapé est mémorisé)
    let nib_id = ui.scope_id().with(("hex-demi", c.name.as_str()));
    let mut edit = None;
    let mut clicked = None;
    let mut sub = child_ui(ui, c, rect.shrink(3.0), Layout::top_down(egui::Align::Min));
    let width = x_ascii + if ascii { per as f32 * cw + 8.0 } else { 0.0 };
    egui::ScrollArea::both().id_salt(("hex", c.name.as_str())).auto_shrink(false).show_rows(&mut sub, row_h, rows, |ui, range| {
        for row in range {
            let (line, resp) = ui.allocate_exact_size(vec2(width, row_h), Sense::click());
            let p = ui.painter();
            p.text(line.left_center(), Align2::LEFT_CENTER, format!("{:0w$X}", base + row * per, w = addr_digits), font.clone(), pal.lineno);
            for col in 0..per {
                let i = row * per + col;
                let Some(b) = data.get(i) else { break };
                let x = line.min.x + x_hex + col as f32 * 3.0 * cw + if col >= per / 2 && per >= 8 { cw * 0.5 } else { 0.0 };
                let cell = Rect::from_min_size(pos2(x - cw * 0.3, line.min.y), vec2(cw * 2.6, row_h));
                let colr = if *b == 0 {
                    pal.comment
                } else if b.is_ascii_graphic() {
                    pal.text
                } else {
                    pal.gword
                };
                if sel == i as i64 {
                    p.rect_filled(cell, 2, ui.visuals().selection.bg_fill);
                }
                p.text(
                    pos2(x, line.center().y),
                    Align2::LEFT_CENTER,
                    format!("{b:02X}"),
                    font.clone(),
                    if sel == i as i64 { Color32::WHITE } else { colr },
                );
                if ascii {
                    let ax = line.min.x + x_ascii + col as f32 * cw;
                    let ch = if b.is_ascii_graphic() || *b == b' ' { *b as char } else { '.' };
                    if sel == i as i64 {
                        p.rect_filled(
                            Rect::from_min_size(pos2(ax, line.min.y), vec2(cw, row_h)),
                            1,
                            ui.visuals().selection.bg_fill.gamma_multiply(0.6),
                        );
                    }
                    p.text(
                        pos2(ax, line.center().y),
                        Align2::LEFT_CENTER,
                        ch.to_string(),
                        font.clone(),
                        if ch == '.' { pal.comment } else { pal.number },
                    );
                }
            }
            if resp.clicked()
                && let Some(pos) = resp.interact_pointer_pos()
            {
                let rel = pos.x - line.min.x;
                let col = if ascii && rel >= x_ascii { ((rel - x_ascii) / cw) as usize } else { (((rel - x_hex).max(0.0)) / (3.0 * cw)) as usize };
                if col < per && row * per + col < data.len() {
                    clicked = Some(row * per + col);
                }
            }
        }
    });
    if ascii {
        let x = rect.min.x + 3.0 + x_ascii - cw * 0.6;
        ui.painter().vline(x, rect.y_range(), Stroke::new(1.0, pal.lineno.gamma_multiply(0.35)));
    }
    if let Some(i) = clicked {
        sel = i as i64;
        ui.data_mut(|d| d.remove::<u8>(nib_id));
        super::extra::take_keyboard(ui, &c.name);
        c.set("Selected", Value::Int(sel));
        r.emit(c, "OnSelect", i.to_string());
    }
    // clavier : flèches pour se déplacer, chiffres hexa pour modifier
    let has_focus = super::extra::keyboard_owner(ui) == c.name && sel >= 0;
    if has_focus && !r.design && !ui.ctx().egui_wants_keyboard_input() {
        let (mut d_sel, mut digit) = (0i64, None);
        ui.input(|i| {
            for ev in &i.events {
                match ev {
                    egui::Event::Key { key, pressed: true, .. } => match key {
                        egui::Key::ArrowRight => d_sel = 1,
                        egui::Key::ArrowLeft => d_sel = -1,
                        egui::Key::ArrowDown => d_sel = per as i64,
                        egui::Key::ArrowUp => d_sel = -(per as i64),
                        egui::Key::Escape => d_sel = i64::MIN,
                        _ => {}
                    },
                    egui::Event::Text(t) => {
                        if let Some(h) = t.chars().next().and_then(|ch| ch.to_digit(16)) {
                            digit = Some(h as u8);
                        }
                    }
                    _ => {}
                }
            }
        });
        if d_sel == i64::MIN {
            super::extra::take_keyboard(ui, "");
        } else if d_sel != 0 {
            let n = (sel + d_sel).clamp(0, data.len() as i64 - 1);
            ui.data_mut(|d| d.remove::<u8>(nib_id));
            if n != sel {
                c.set("Selected", Value::Int(n));
                r.emit(c, "OnSelect", n.to_string());
            }
        }
        if let (true, Some(h)) = (editable, digit) {
            let i = sel as usize;
            match ui.data_mut(|d| d.get_temp::<u8>(nib_id)) {
                None => {
                    ui.data_mut(|d| d.insert_temp(nib_id, h));
                    data[i] = (h << 4) | (data[i] & 0x0F);
                }
                Some(hi) => {
                    ui.data_mut(|d| d.remove::<u8>(nib_id));
                    data[i] = (hi << 4) | h;
                    if i + 1 < data.len() {
                        c.set("Selected", Value::Int(sel + 1));
                    }
                }
            }
            edit = Some((i, data[i]));
        }
    }
    if let Some((i, b)) = edit {
        c.set("Data", Value::Text(to_hex(&data)));
        r.emit(c, "OnChange", format!("{i};{b:02X}"));
    }
}
