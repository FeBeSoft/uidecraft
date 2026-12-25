//! Démonstration du Splitter et du PopupMenu.
//! `cargo run -p uidecraft-runtime --example volets`

use uidecraft_runtime::model::{Align, Form, Value};
use uidecraft_runtime::prelude::*;
use uidecraft_runtime::registry::Registry;

fn form() -> Form {
    let reg = Registry::builtin();
    let mut f =
        Form { name: "VoletsForm".into(), caption: "UIdeCraft - Splitter et PopupMenu".into(), width: 900.0, height: 560.0, ..Default::default() };
    let mut add = |kind: &str, name: &str, align: Align, w: f32, h: f32, props: &[(&str, Value)]| {
        if let Some(d) = reg.get(kind) {
            let mut c = d.instantiate(name.into(), 0.0, 0.0);
            c.align = align;
            c.width = w;
            c.height = h;
            for (k, v) in props {
                c.set(k, v.clone());
            }
            f.children.push(c);
        }
    };
    let txt = |s: &str| Value::Text(s.into());
    add("TreeView", "Arbre", Align::Left, 220.0, 0.0, &[("PopupMenu", txt("MenuArbre"))]);
    add("Splitter", "Splitter1", Align::Left, 6.0, 0.0, &[]);
    add(
        "Memo",
        "Journal",
        Align::Bottom,
        0.0,
        140.0,
        &[("Monospace", Value::Bool(true)), ("Text", txt("Clic droit sur l'arbre ou l'éditeur ; glisser les séparateurs."))],
    );
    add("Splitter", "Splitter2", Align::Bottom, 0.0, 6.0, &[]);
    add("CodeEditor", "Code", Align::Client, 0.0, 0.0, &[("PopupMenu", txt("MenuCode"))]);
    add(
        "PopupMenu",
        "MenuCode",
        Align::None,
        28.0,
        28.0,
        &[("Items", txt("Couper\nCopier\nColler\n-\nInsérer>G0 Z5\nInsérer>M3 S12000\nInsérer>M5\n-\n[x]Coloration"))],
    );
    add("PopupMenu", "MenuArbre", Align::None, 28.0, 28.0, &[("Items", txt("Ouvrir\nRenommer\n-\nSupprimer"))]);
    f
}

struct Demo;

impl FormLogic for Demo {
    fn dispatch(&mut self, host: &mut FormHost, e: &Event) {
        host.append_line("Journal", &format!("{}.{}({:?})", e.component, e.event, e.arg));
        if let ("MenuCode", "OnItemClick") = (e.component.as_str(), e.event.as_str())
            && let Some(code) = e.arg.strip_prefix("Insérer/")
        {
            let t = host.text("Code");
            host.set_text("Code", format!("{t}\n{code}"));
        }
    }
}

fn main() -> eframe::Result {
    uidecraft_runtime::run_host(FormHost::new(form()), Demo)
}
