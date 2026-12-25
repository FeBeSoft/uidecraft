//! # uidecraft-runtime
//!
//! Exécute les fiches conçues avec UIdeCraft : modèle `.form` (RON), catalogue des
//! composants et rendu egui. C'est la même bibliothèque qu'utilise le concepteur,
//! d'où le vrai WYSIWYG.
//!
//! Une application générée ressemble à :
//!
//! ```ignore
//! fn main() -> eframe::Result {
//!     uidecraft_runtime::run(main_form_gen::FORM_SOURCE, main_form::MainForm::default())
//! }
//! ```

pub mod host;
pub mod icons;
pub mod model;
pub mod registry;
pub mod render;
pub mod ribbon;

pub use eframe;
pub use eframe::egui;

pub mod prelude {
    pub use crate::FormLogic;
    pub use crate::host::FormHost;
    pub use crate::model::{Align, Component, Form, Value};
    pub use crate::render::Event;
}

use host::FormHost;
use render::Event;

/// Logique d'une fiche : implémentée par le fichier `<fiche>_gen.rs` généré,
/// qui aiguille chaque événement vers le gestionnaire écrit par l'utilisateur.
pub trait FormLogic {
    fn dispatch(&mut self, host: &mut FormHost, event: &Event);
    /// Appelé à chaque image, avant le rendu (animations, lecture série...).
    fn tick(&mut self, _host: &mut FormHost, _ctx: &egui::Context) {}
    /// Pour enregistrer des rendus personnalisés au démarrage.
    fn setup(&mut self, _host: &mut FormHost) {}
}

struct RunApp<L: FormLogic> {
    host: FormHost,
    logic: L,
}

impl<L: FormLogic> eframe::App for RunApp<L> {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.logic.tick(&mut self.host, &ctx);
        egui::CentralPanel::default().frame(egui::Frame::central_panel(ui.style()).inner_margin(0)).show(ui, |ui| {
            let events = self.host.show(ui);
            for e in &events {
                self.logic.dispatch(&mut self.host, e);
            }
            if !events.is_empty() {
                ctx.request_repaint();
            }
        });
    }
}

/// Lance une fenêtre native affichant la fiche décrite par `form_source` (RON).
pub fn run<L: FormLogic + 'static>(form_source: &str, logic: L) -> eframe::Result {
    let host = match FormHost::from_ron(form_source) {
        Ok(h) => h,
        Err(e) => return Err(eframe::Error::AppCreation(format!("fiche invalide : {e}").into())),
    };
    run_host(host, logic)
}

pub fn run_host<L: FormLogic + 'static>(mut host: FormHost, mut logic: L) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title(host.form.caption.clone()).with_inner_size([host.form.width, host.form.height]),
        ..Default::default()
    };
    logic.setup(&mut host);
    let title = host.form.caption.clone();
    eframe::run_native(
        &title,
        options,
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            host.apply_theme(&cc.egui_ctx);
            Ok(Box::new(RunApp { host, logic }))
        }),
    )
}
