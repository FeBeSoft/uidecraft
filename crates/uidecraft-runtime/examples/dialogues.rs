//! Démonstration des Dialogues, du CodeEditor, du HexView et des jauges / boutons rotatifs.
//! `cargo run -p uidecraft-runtime --example dialogues`
//!
//! Montre l'équivalent de `if OpenDialog1.Execute then Memo1.Lines.LoadFromFile(...)` :
//! le clic appelle `host.execute("OpenDialog1")`, le chemin revient dans OnClose.

use uidecraft_runtime::model::{Form, Value};
use uidecraft_runtime::prelude::*;
use uidecraft_runtime::registry::Registry;

fn form() -> Form {
    let reg = Registry::builtin();
    let mut f =
        Form { name: "DemoForm".into(), caption: "UIdeCraft - Dialogues et éditeurs".into(), width: 1100.0, height: 640.0, ..Default::default() };
    let mut add = |kind: &str, name: &str, l: f32, t: f32, w: f32, h: f32, props: &[(&str, Value)]| {
        if let Some(d) = reg.get(kind) {
            let mut c = d.instantiate(name.into(), l, t);
            c.width = w;
            c.height = h;
            for (k, v) in props {
                c.set(k, v.clone());
            }
            f.children.push(c);
        }
    };
    let txt = |s: &str| Value::Text(s.into());
    add(
        "ToolBar",
        "ToolBar1",
        0.0,
        0.0,
        0.0,
        32.0,
        &[("Buttons", txt("Ouvrir G-code;Enregistrer sous;Dossier;|;Message;Question;|;Envoyer ligne suivante"))],
    );
    add("CodeEditor", "Code", 10.0, 44.0, 420.0, 300.0, &[]);
    add("HexView", "Hex", 440.0, 44.0, 520.0, 160.0, &[("Editable", Value::Bool(true))]);
    add("TreeView", "Arbre", 440.0, 214.0, 220.0, 200.0, &[("MultiSelect", Value::Bool(true))]);
    add("Gauge", "Charge", 670.0, 214.0, 150.0, 120.0, &[("Caption", txt("% broche")), ("Value", Value::Float(78.0))]);
    add("Gauge", "Anneau", 830.0, 214.0, 120.0, 120.0, &[("Kind", txt("Anneau")), ("Value", Value::Float(42.0))]);
    add("Gauge", "Barre", 670.0, 344.0, 280.0, 60.0, &[("Kind", txt("Barre horizontale")), ("Value", Value::Float(93.0))]);
    add(
        "Knob",
        "Vitesse",
        970.0,
        44.0,
        110.0,
        120.0,
        &[
            ("Caption", txt("Vitesse")),
            ("Max", Value::Float(24000.0)),
            ("Position", Value::Float(12000.0)),
            ("Step", Value::Float(500.0)),
            ("Default", Value::Float(12000.0)),
        ],
    );
    add(
        "Knob",
        "Fin",
        970.0,
        174.0,
        110.0,
        120.0,
        &[("Caption", txt("Réglage fin")), ("Turns", Value::Float(3.0)), ("Style", txt("Point")), ("Decimals", Value::Int(1))],
    );
    add(
        "Knob",
        "Log",
        970.0,
        304.0,
        110.0,
        120.0,
        &[
            ("Caption", txt("Log 1-1000")),
            ("Min", Value::Float(1.0)),
            ("Max", Value::Float(1000.0)),
            ("Position", Value::Float(10.0)),
            ("Logarithmic", Value::Bool(true)),
            ("Style", txt("Arc")),
        ],
    );
    add(
        "Memo",
        "Journal",
        10.0,
        354.0,
        420.0,
        270.0,
        &[("Monospace", Value::Bool(true)), ("ReadOnly", Value::Bool(true)), ("Text", txt("Événements :"))],
    );
    add("OpenDialog", "OpenDialog1", 450.0, 430.0, 28.0, 28.0, &[]);
    add("SaveDialog", "SaveDialog1", 484.0, 430.0, 28.0, 28.0, &[]);
    add("SelectDirDialog", "SelectDirDialog1", 518.0, 430.0, 28.0, 28.0, &[]);
    add("MessageDialog", "MessageDialog1", 552.0, 430.0, 28.0, 28.0, &[]);
    add(
        "MessageDialog",
        "Question1",
        586.0,
        430.0,
        28.0,
        28.0,
        &[
            ("Title", txt("Confirmation")),
            ("Message", txt("Lancer l'usinage maintenant ?")),
            ("Kind", txt("Question")),
            ("Buttons", txt("Oui;Non;Annuler")),
        ],
    );
    f
}

#[derive(Default)]
struct Demo {
    line: usize,
}

impl FormLogic for Demo {
    fn dispatch(&mut self, host: &mut FormHost, e: &Event) {
        if e.event != "OnTimer" {
            host.append_line("Journal", &format!("{}.{}({:?})", e.component, e.event, e.arg));
        }
        match (e.component.as_str(), e.event.as_str(), e.arg.as_str()) {
            ("ToolBar1", "OnButtonClick", "Ouvrir G-code") => host.execute("OpenDialog1"),
            ("ToolBar1", "OnButtonClick", "Enregistrer sous") => host.execute("SaveDialog1"),
            ("ToolBar1", "OnButtonClick", "Dossier") => host.execute("SelectDirDialog1"),
            ("ToolBar1", "OnButtonClick", "Message") => host.execute("MessageDialog1"),
            ("ToolBar1", "OnButtonClick", "Question") => host.execute("Question1"),
            ("ToolBar1", "OnButtonClick", "Envoyer ligne suivante") => {
                let n = host.text("Code").lines().count();
                self.line = if self.line >= n { 1 } else { self.line + 1 };
                host.set_current_line("Code", self.line);
            }
            ("OpenDialog1", "OnClose", path) => match std::fs::read(path) {
                Ok(bytes) => {
                    host.set_text("Code", String::from_utf8_lossy(&bytes).to_string());
                    host.set_bytes("Hex", &bytes[..bytes.len().min(4096)]);
                }
                Err(err) => host.show_message("Lecture impossible", &err.to_string()),
            },
            ("SaveDialog1", "OnClose", path) => {
                if let Err(err) = std::fs::write(path, host.text("Code")) {
                    host.show_message("Écriture impossible", &err.to_string());
                }
            }
            ("Vitesse", "OnChange", v) => {
                let pct = v.parse::<f64>().unwrap_or(0.0) / 240.0;
                host.set("Charge", "Value", Value::Float(pct));
            }
            _ => {}
        }
    }
}

fn main() -> eframe::Result {
    uidecraft_runtime::run_host(FormHost::new(form()), Demo::default())
}
