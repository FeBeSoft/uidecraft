//! Fiche de démonstration ouverte au démarrage : un petit atelier CNC façon MakerCraft.

use uidecraft_runtime::model::{Align, Component, Form, FormTheme, Value};
use uidecraft_runtime::registry::Registry;

#[allow(clippy::too_many_arguments)]
fn mk(reg: &Registry, kind: &str, name: &str, align: Align, l: f32, t: f32, w: f32, h: f32) -> Component {
    let mut c = reg.get(kind).map(|d| d.instantiate(name.to_owned(), l, t)).unwrap_or_else(|| Component {
        name: name.to_owned(),
        kind: kind.to_owned(),
        align,
        left: l,
        top: t,
        width: w,
        height: h,
        props: Default::default(),
        events: Default::default(),
        children: Vec::new(),
    });
    c.align = align;
    c.width = w;
    c.height = h;
    c
}

fn txt(c: &mut Component, k: &str, v: &str) {
    c.set(k, Value::Text(v.to_owned()));
}

pub fn demo_form() -> Form {
    let reg = Registry::builtin();
    let mut f =
        Form { name: "MainForm".into(), caption: "Mon atelier CNC".into(), width: 900.0, height: 600.0, theme: FormTheme::Sombre, ..Form::default() };
    let menu = mk(&reg, "MainMenu", "MainMenu1", Align::Top, 0.0, 0.0, 0.0, 24.0);
    let mut tb = mk(&reg, "ToolBar", "ToolBar1", Align::Top, 0.0, 0.0, 0.0, 32.0);
    txt(&mut tb, "Buttons", "Nouveau;Ouvrir;Enregistrer;|;▶ Départ;⏸ Pause;⏹ Stop");
    tb.events.insert("OnButtonClick".into(), "tool_bar1_button_click".into());
    let mut sb = mk(&reg, "StatusBar", "StatusBar1", Align::Bottom, 0.0, 0.0, 0.0, 22.0);
    txt(&mut sb, "Panels", "Prêt;Grbl 1.1h;COM3 115200");

    let mut left = mk(&reg, "Panel", "PanelMachine", Align::Left, 0.0, 0.0, 236.0, 0.0);
    let mut gb = mk(&reg, "GroupBox", "GroupBoxPosition", Align::None, 4.0, 4.0, 220.0, 136.0);
    txt(&mut gb, "Caption", "Position");
    gb.children.push(mk(&reg, "DRO", "DRO1", Align::None, 4.0, 4.0, 202.0, 100.0));
    let mut gj = mk(&reg, "GroupBox", "GroupBoxJog", Align::None, 4.0, 148.0, 220.0, 196.0);
    txt(&mut gj, "Caption", "Déplacements");
    let mut jog = mk(&reg, "JogPad", "JogPad1", Align::None, 4.0, 4.0, 202.0, 160.0);
    jog.events.insert("OnJog".into(), "jog_pad1_jog".into());
    gj.children.push(jog);
    let mut lbl = mk(&reg, "Label", "LabelBroche", Align::None, 8.0, 356.0, 120.0, 20.0);
    txt(&mut lbl, "Caption", "Broche (tr/min)");
    let mut tr = mk(&reg, "TrackBar", "TrackBarBroche", Align::None, 8.0, 380.0, 216.0, 24.0);
    tr.set("Max", Value::Float(24000.0));
    tr.set("Position", Value::Float(12000.0));
    let mut ck = mk(&reg, "CheckBox", "CheckBoxArrosage", Align::None, 8.0, 412.0, 160.0, 22.0);
    txt(&mut ck, "Caption", "Arrosage");
    let mut bz = mk(&reg, "Button", "ButtonOrigine", Align::None, 8.0, 444.0, 216.0, 30.0);
    txt(&mut bz, "Caption", "Prise d'origine");
    bz.events.insert("OnClick".into(), "button_origine_click".into());
    left.children = vec![gb, gj, lbl, tr, ck, bz];

    let mut pc = mk(&reg, "PageControl", "PageControl1", Align::Client, 0.0, 0.0, 0.0, 0.0);
    let mut t1 = mk(&reg, "TabSheet", "TabDessin", Align::Client, 0.0, 0.0, 0.0, 0.0);
    txt(&mut t1, "Caption", "Dessin");
    t1.children.push(mk(&reg, "Canvas2D", "Canvas2D1", Align::Client, 0.0, 0.0, 0.0, 0.0));
    let mut t2 = mk(&reg, "TabSheet", "TabConsole", Align::Client, 0.0, 0.0, 0.0, 0.0);
    txt(&mut t2, "Caption", "Console");
    let mut cons = mk(&reg, "GCodeConsole", "Console1", Align::Client, 0.0, 0.0, 0.0, 0.0);
    cons.events.insert("OnCommand".into(), "console1_command".into());
    t2.children.push(cons);
    pc.children = vec![t1, t2];

    f.children = vec![menu, tb, sb, left, pc];
    f
}

#[cfg(test)]
mod tests {
    /// Génère le projet de démonstration dans $UIDECRAFT_DEMO_DIR (test manuel).
    #[test]
    #[ignore]
    fn generer_demo() {
        let Some(dir) = std::env::var_os("UIDECRAFT_DEMO_DIR") else { return };
        let reg = uidecraft_runtime::registry::Registry::builtin();
        let f = super::demo_form();
        let info = uidecraft_codegen::ProjectInfo::for_dir(std::path::Path::new(&dir), &f);
        let rep = uidecraft_codegen::generate_project(&f, std::path::Path::new(&dir), &info, &reg).unwrap_or_else(|e| panic!("{e}"));
        assert!(!rep.new_handlers.is_empty());
    }
}
