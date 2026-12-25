//! Textes de l'« À propos » d'UIdeCraft. L'affichage des sept onglets est commun aux logiciels
//! FeBe (`a_propos.rs`, copie de `_commun\rust\a_propos.rs`).

use crate::a_propos::{self, Images, Logiciel, Theme};
use eframe::egui::{self, RichText, TextureHandle, Ui};

const NOM: &str = "UIdeCraft";
const DROITS: &str = "© 2026 Emmanuel Firre";
const SITE: &str = "https://uidecraft.fe-be.fr/";
const CONTACT: &str = "uidecraft@fe-be.fr";
const DEPOT: &str = "https://github.com/FeBeSoft/uidecraft";

/// Version affichée dans la barre de titre, le journal et l'« À propos ».
pub fn version() -> String {
    format!("{} alpha", env!("CARGO_PKG_VERSION"))
}

const ACCROCHE: &str = "Dessiner des interfaces egui à la souris, comme avec Delphi";

const PRESENTATION: &str = "UIdeCraft sert à dessiner les fenêtres d'une application Rust : on pose les composants sur une fiche, on règle leurs propriétés et leurs événements dans l'inspecteur, puis on génère un projet Cargo prêt à compiler. Le code que vous écrivez dans les gestionnaires d'événements est conservé d'une génération à l'autre.

C'est une version alpha : le format des fiches peut encore changer. Gardez une copie de vos projets.";

const ORIGINE: &str =
    "UIdeCraft est né de l'envie de retrouver en Rust le confort de conception de Delphi 7 pour dessiner les interfaces de ces outils.";

const TEXTE_DROITS: &str = "Ce programme est un logiciel libre : vous pouvez le redistribuer et/ou le modifier selon les termes de la Licence publique générale GNU (GPL) publiée par la Free Software Foundation, version 3 de la licence ou (à votre choix) toute version ultérieure.

Ce programme est distribué dans l'espoir qu'il sera utile, mais SANS AUCUNE GARANTIE, sans même la garantie implicite de QUALITÉ MARCHANDE ou d'ADÉQUATION À UN USAGE PARTICULIER. Le texte complet de la licence est dans le fichier LICENSE fourni avec le programme.

En pratique, la GPL-3 impose à toute personne qui redistribue UIdeCraft, modifié ou non :
• de conserver les mentions de droits d'auteur (donc le nom de l'auteur) et la licence ;
• de fournir le code source, y compris de ses modifications, sous la même licence ;
• d'indiquer clairement qu'une version a été modifiée.

Le code que UIdeCraft génère dans vos projets (fiches, gestionnaires, Cargo.toml) vous appartient : vous le diffusez sous la licence de votre choix. La bibliothèque uidecraft-runtime, intégrée à vos applications, est sous licence MIT ou Apache-2.0, au choix : elle demande seulement de conserver sa notice de droits d'auteur.

Marques : Delphi appartient à Embarcadero. UIdeCraft n'est ni affilié à Embarcadero ni approuvé par lui ; il s'en inspire seulement pour l'ergonomie.

Composants tiers (licences compatibles avec la GPL-3) :
• egui, eframe, egui_extras : MIT / Apache-2.0
• serde, ron, toml : MIT / Apache-2.0
• rfd, image, winresource : MIT / Apache-2.0";

/// Ce que fait UIdeCraft en particulier, affiché après la déclaration commune.
const RGPD: &str = "UIdeCraft en particulier : il ne fait aucune connexion réseau. Les fiches, projets et le code Rust généré sont enregistrés sur votre ordinateur, là où vous les placez, et n'en sortent que si vous les envoyez vous-même. Les applications générées par UIdeCraft n'embarquent ni télémétrie ni collecte de données. Il n'y a pas de vérification automatique des mises à jour pour l'instant. Les liens de cette fenêtre s'ouvrent dans votre navigateur, seulement si vous cliquez dessus.";

/// (titre, crate de Cargo.lock pour la version ou "", rôle, adresse)
const SOURCES: &[(&str, &str, &str, &str)] = &[
    ("egui / eframe", "eframe", "Bibliothèque d'interface de l'IDE et des applications générées", "https://github.com/emilk/egui"),
    ("egui-rad-builder", "", "Concepteur visuel pour egui, source d'inspiration", "https://lib.rs/crates/egui-rad-builder"),
    ("Delphi 7", "", "Modèle d'ergonomie : fiches, inspecteur d'objets, bureaux", "https://fr.wikipedia.org/wiki/Delphi_(logiciel)"),
    ("Lazarus", "", "EDI libre dans l'esprit de Delphi", "https://www.lazarus-ide.org/"),
    ("RON", "ron", "Format des fiches .form et des projets .uideproj", "https://github.com/ron-rs/ron"),
    ("serde", "serde", "Lecture et écriture des fiches et des réglages", "https://github.com/serde-rs/serde"),
    ("toml", "toml", "Format des composants perso", "https://github.com/toml-rs/toml"),
    ("rfd", "rfd", "Fenêtres de choix de fichier", "https://github.com/PolyMeilex/rfd"),
    ("image", "image", "Lecture des images", "https://github.com/image-rs/image"),
    ("Rust", "", "Langage de l'IDE et des applications générées", "https://www.rust-lang.org/"),
];

const REMERCIEMENTS: &str = "Merci à tous ceux dont le travail a rendu UIdeCraft possible :

• Emil Ernerfeldt et les contributeurs d'egui et d'eframe, la bibliothèque d'interface de tous les outils FeBe ;
• les auteurs d'egui-rad-builder, première idée de concepteur visuel pour egui ;
• Borland et l'équipe de Delphi 7, dont l'environnement (fiches, inspecteur d'objets, fenêtres ancrables, bureaux) reste un modèle ;
• l'équipe de Lazarus, qui fait vivre cet esprit en logiciel libre ;
• les équipes de Rust, serde, RON, toml et rfd.

Et merci à vous d'utiliser UIdeCraft : vos retours (onglet Contact) aident à l'améliorer.";

const MISES_A_JOUR: &str = "UIdeCraft ne cherche pas les mises à jour tout seul : les nouvelles versions sont annoncées sur le site et sur GitHub. Pour mettre à jour, fermer UIdeCraft et remplacer son dossier par le nouveau, runtime compris.";

const TEXTE_CONTACT: &str = "Une idée, un composant à ajouter ou un problème : écrivez à l'adresse d'UIdeCraft. Pour un défaut, joignez les informations de version et, si possible, la fiche .form, et dites ce que vous attendiez. Pour tout le reste, utilisez l'adresse principale FeBe.";

/// Informations à copier pour un signalement.
fn infos_version() -> String {
    format!(
        "UIdeCraft {}\neframe/egui {}\nSystème : {} {}\nRéglages : {}",
        version(),
        a_propos::version_de("eframe"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        crate::config::config_dir().display()
    )
}

/// Icône et photo de l'auteur, chargées à la première ouverture de l'« À propos ».
pub struct Textures {
    logo: Option<TextureHandle>,
    photo: Option<TextureHandle>,
}

impl Textures {
    pub fn charger(ctx: &egui::Context) -> Self {
        Self {
            logo: texture(ctx, "a-propos-logo", include_bytes!("../../../assets/uidecraft-256.png")),
            photo: texture(ctx, "a-propos-auteur", a_propos::AUTEUR_JPG),
        }
    }
}

fn texture(ctx: &egui::Context, nom: &str, octets: &[u8]) -> Option<TextureHandle> {
    let img = image::load_from_memory(octets).ok()?.to_rgba8();
    let taille = [img.width() as usize, img.height() as usize];
    let img = egui::ColorImage::from_rgba_unmultiplied(taille, img.as_raw());
    Some(ctx.load_texture(nom, img, egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear))))
}

/// Contenu de l'onglet `onglet` (rang dans `a_propos::ONGLETS`), aux couleurs de l'IDE.
pub fn afficher(ui: &mut Ui, onglet: usize, images: &Textures, composants_perso: usize) {
    let version = format!("v{}", version());
    let infos = infos_version();
    let logiciel = Logiciel {
        nom: NOM,
        version: &version,
        droits: DROITS,
        site: SITE,
        contact: CONTACT,
        depot: DEPOT,
        biblio: "eframe",
        accroche: ACCROCHE,
        presentation: PRESENTATION,
        origine: ORIGINE,
        texte_droits: TEXTE_DROITS,
        rgpd: RGPD,
        sources: SOURCES,
        remerciements: REMERCIEMENTS,
        mises_a_jour: MISES_A_JOUR,
        verification: false,
        texte_contact: TEXTE_CONTACT,
        infos_version: &infos,
    };
    let v = ui.visuals();
    let theme = Theme {
        texte: v.widgets.inactive.text_color(),
        gris: v.text_color(),
        lien: v.hyperlink_color,
        cadre: v.extreme_bg_color,
        trait_: v.widgets.noninteractive.bg_stroke.color,
        survol: v.widgets.hovered.weak_bg_fill,
    };
    let images = Images { logo: images.logo.as_ref(), photo: images.photo.as_ref() };
    a_propos::afficher(ui, onglet, &logiciel, &theme, &images, &mut |ui| {
        if composants_perso > 0 {
            ui.add_space(8.0);
            ui.label(RichText::new(format!("Fichiers de composants perso chargés : {composants_perso}")).size(13.0).color(theme.gris));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn textes_selon_la_regle_febe() {
        for t in [ACCROCHE, PRESENTATION, ORIGINE, TEXTE_DROITS, RGPD, REMERCIEMENTS, MISES_A_JOUR, TEXTE_CONTACT] {
            assert!(!t.contains(['\u{2014}', '\u{2013}']), "tiret long dans : {t}");
        }
        for (nom, biblio, _, adresse) in SOURCES {
            assert!(adresse.starts_with("https://"), "{nom}");
            assert!(biblio.is_empty() || a_propos::version_de(biblio) != "?", "{nom} : version absente");
        }
    }
}
