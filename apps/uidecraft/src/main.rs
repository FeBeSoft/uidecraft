//! UIdeCraft - concepteur d'interfaces egui façon Delphi.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod a_propos;
mod about;
mod app;
mod config;
mod demo;
mod designer;
mod inspector;
mod options;
mod palette;
mod plugins;
mod project;
mod texte_lie;
mod ruban;
mod theme;
mod widgets;
mod workspace;

use eframe::egui;

fn main() -> eframe::Result {
    let open = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    let settings = config::Settings::load();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("UIdeCraft")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([900.0, 600.0])
        .with_icon(std::sync::Arc::new(theme::icon()));
    // fenêtre principale à sa dernière place (espace de travail)
    if settings.restore_workspace {
        let l = &settings.layout;
        if let Some(p) = l.main_pos {
            viewport = viewport.with_position(p);
        }
        if let Some(s) = l.main_size {
            viewport = viewport.with_inner_size(s);
        }
        viewport = viewport.with_maximized(l.maximized);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("UIdeCraft", options, Box::new(move |cc| Ok(Box::new(app::IdeApp::new(cc, open, settings)))))
}
