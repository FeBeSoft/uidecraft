//! Écrit une fiche de démonstration avec les composants des palettes étoffées.
//! `cargo run -p uidecraft-runtime --example fiche_palette -- sortie.form`

use uidecraft_runtime::model::Form;
use uidecraft_runtime::registry::Registry;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "palette.form".into());
    let reg = Registry::builtin();
    let mut f = Form { name: "PaletteForm".into(), caption: "Palette étoffée".into(), width: 1000.0, height: 640.0, ..Default::default() };
    let place: &[(&str, f32, f32, f32, f32)] = &[
        ("ToggleButton", 10.0, 10.0, 110.0, 26.0),
        ("MenuButton", 130.0, 10.0, 110.0, 26.0),
        ("LinkLabel", 250.0, 14.0, 110.0, 20.0),
        ("IconButton", 370.0, 8.0, 130.0, 30.0),
        ("SpeedButton", 510.0, 8.0, 30.0, 30.0),
        ("SpeedButton", 544.0, 8.0, 30.0, 30.0),
        ("ColorButton", 590.0, 10.0, 60.0, 26.0),
        ("DatePicker", 660.0, 10.0, 180.0, 26.0),
        ("Spinner", 850.0, 10.0, 26.0, 26.0),
        ("Timer", 890.0, 8.0, 30.0, 30.0),
        ("RadioGroup", 10.0, 50.0, 170.0, 110.0),
        ("LabeledEdit", 190.0, 50.0, 260.0, 24.0),
        ("Shape", 190.0, 86.0, 80.0, 70.0),
        ("Bevel", 280.0, 86.0, 170.0, 70.0),
        ("Expander", 460.0, 50.0, 220.0, 110.0),
        ("Led", 700.0, 50.0, 130.0, 22.0),
        ("Led", 700.0, 76.0, 130.0, 22.0),
        ("Knob", 840.0, 50.0, 90.0, 110.0),
        ("CheckListBox", 10.0, 170.0, 170.0, 120.0),
        ("TreeView", 190.0, 170.0, 200.0, 200.0),
        ("StringGrid", 400.0, 170.0, 300.0, 140.0),
        ("Gauge", 710.0, 170.0, 150.0, 120.0),
        ("Gauge", 870.0, 170.0, 60.0, 140.0),
        ("Chart", 400.0, 320.0, 300.0, 170.0),
        ("Gauge", 710.0, 320.0, 150.0, 120.0),
    ];
    let mut n = std::collections::HashMap::<&str, usize>::new();
    for (kind, l, t, w, h) in place {
        let i = n.entry(kind).or_default();
        *i += 1;
        let Some(d) = reg.get(kind) else { continue };
        let mut c = d.instantiate(format!("{kind}{i}"), *l, *t);
        c.width = *w;
        c.height = *h;
        f.children.push(c);
    }
    // variantes
    for c in &mut f.children {
        match c.name.as_str() {
            "Led2" => {
                c.set("State", uidecraft_runtime::model::Value::Bool(false));
                c.set("Caption", uidecraft_runtime::model::Value::Text("Alarme".into()));
            }
            "Gauge2" => c.set("Kind", uidecraft_runtime::model::Value::Text("Barre verticale".into())),
            "Gauge3" => {
                c.set("Kind", uidecraft_runtime::model::Value::Text("Arc".into()));
                c.set("Value", uidecraft_runtime::model::Value::Float(88.0));
            }
            "SpeedButton2" => c.set("Icon", uidecraft_runtime::model::Value::Text("magnet".into())),
            "Shape1" => c.set("Shape", uidecraft_runtime::model::Value::Text("Ellipse".into())),
            _ => {}
        }
    }
    let ex = reg.get("Label").map(|d| d.instantiate("LabelDansExpander".into(), 6.0, 6.0));
    if let (Some(e), Some(l)) = (f.children.iter_mut().find(|c| c.kind == "Expander"), ex) {
        e.children.push(l);
    }
    std::fs::write(&out, f.to_ron().unwrap_or_default()).unwrap_or_else(|e| eprintln!("{e}"));
    println!("écrit : {out}");
}
