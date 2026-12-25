//! Jeu de couleurs de l'IDE, à dominante violette.

use eframe::egui::{self, Color32, CornerRadius, Stroke, Visuals};

pub const VIOLET: Color32 = Color32::from_rgb(124, 58, 237); // #7C3AED
pub const VIOLET_VIF: Color32 = Color32::from_rgb(167, 139, 250); // #A78BFA
pub const LILAS: Color32 = Color32::from_rgb(221, 214, 254); // #DDD6FE
pub const VIOLET_FONCE: Color32 = Color32::from_rgb(76, 29, 149); // #4C1D95
pub const FOND: Color32 = Color32::from_rgb(27, 24, 38);
pub const FOND_PANNEAU: Color32 = Color32::from_rgb(33, 29, 47);
pub const FOND_ZONE: Color32 = Color32::from_rgb(20, 18, 29);
pub const ACCENT: Color32 = Color32::from_rgb(250, 204, 21); // jaune : poignées de redimensionnement

/// Fond de la zone de conception.
pub fn fond(dark: bool) -> Color32 {
    if dark { FOND } else { Color32::from_rgb(226, 222, 238) }
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    if !dark {
        apply_light(ctx);
        return;
    }
    let mut v = Visuals::dark();
    v.panel_fill = FOND_PANNEAU;
    v.window_fill = FOND_PANNEAU;
    v.extreme_bg_color = FOND_ZONE;
    v.faint_bg_color = Color32::from_rgb(40, 35, 58);
    v.code_bg_color = FOND_ZONE;
    v.hyperlink_color = VIOLET_VIF;
    v.selection.bg_fill = VIOLET;
    v.selection.stroke = Stroke::new(1.0, LILAS);
    v.window_stroke = Stroke::new(1.0, Color32::from_rgb(70, 55, 110));

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = FOND_PANNEAU;
    w.noninteractive.weak_bg_fill = FOND_PANNEAU;
    w.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(62, 52, 92));
    w.inactive.bg_fill = Color32::from_rgb(48, 40, 72);
    w.inactive.weak_bg_fill = Color32::from_rgb(44, 37, 65);
    w.hovered.bg_fill = Color32::from_rgb(72, 52, 120);
    w.hovered.weak_bg_fill = Color32::from_rgb(66, 48, 110);
    w.hovered.bg_stroke = Stroke::new(1.0, VIOLET_VIF);
    w.active.bg_fill = Color32::from_rgb(109, 40, 217);
    w.active.weak_bg_fill = Color32::from_rgb(109, 40, 217);
    w.active.bg_stroke = Stroke::new(1.0, LILAS);
    w.open.weak_bg_fill = Color32::from_rgb(60, 45, 100);
    for s in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        s.corner_radius = CornerRadius::same(4);
    }
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.set_theme(egui::Theme::Dark);
}

fn apply_light(ctx: &egui::Context) {
    let mut v = Visuals::light();
    v.panel_fill = Color32::from_rgb(246, 244, 251);
    v.window_fill = Color32::from_rgb(250, 249, 253);
    v.faint_bg_color = Color32::from_rgb(236, 232, 247);
    v.extreme_bg_color = Color32::WHITE;
    v.hyperlink_color = VIOLET;
    v.selection.bg_fill = VIOLET_VIF;
    v.selection.stroke = Stroke::new(1.0, VIOLET_FONCE);
    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(206, 198, 228));
    w.inactive.weak_bg_fill = Color32::from_rgb(232, 227, 245);
    w.inactive.bg_fill = Color32::from_rgb(226, 220, 242);
    w.hovered.weak_bg_fill = Color32::from_rgb(221, 214, 254);
    w.hovered.bg_fill = Color32::from_rgb(221, 214, 254);
    w.hovered.bg_stroke = Stroke::new(1.0, VIOLET);
    w.active.weak_bg_fill = VIOLET_VIF;
    w.active.bg_fill = VIOLET_VIF;
    for s in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        s.corner_radius = CornerRadius::same(4);
    }
    ctx.set_visuals_of(egui::Theme::Light, v);
    ctx.set_theme(egui::Theme::Light);
}

/// Icône des fenêtres : version simplifiée de l'icône UIdeCraft, lisible en petite taille
/// (barre des tâches, Alt+Tab). L'exe porte, lui, le .ico multi-tailles (build.rs).
pub fn icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/uidecraft-fenetre.png")).unwrap_or_default()
}
