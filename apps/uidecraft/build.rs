//! Intègre l'icône UIdeCraft et les informations de version dans l'exécutable Windows, et prépare l'À propos
//! commun aux logiciels FeBe (`build_commun.rs`).
//! Sans outil de ressources (rc.exe absent), le build continue avec un simple avertissement.

include!("build_commun.rs");

fn main() {
    a_propos_commun(
        "../../../_commun",
        "../../assets",
        "../../Cargo.lock",
        &["eframe", "egui", "egui_extras", "image", "rfd", "ron", "serde", "toml"],
    );
    let icon = "../../assets/uidecraft.ico";
    println!("cargo:rerun-if-changed={icon}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(icon)
        .set("ProductName", "UIdeCraft")
        .set("FileDescription", "UIdeCraft - concepteur d'interfaces egui façon Delphi")
        .set("LegalCopyright", "GPL-3.0-or-later - Emmanuel Firre (FeBe)");
    if let Err(e) = res.compile() {
        println!("cargo:warning=icône non intégrée : {e}");
    }
}
