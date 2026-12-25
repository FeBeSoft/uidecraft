# Guide d'UIdeCraft

Concepteur d'interfaces graphiques **egui** façon Delphi, pour MakerCraft, Isel Jog, c2d_to_nc et toutes les applis Rust de la famille FeBe.

On pose les composants sur une fiche, on règle leurs propriétés dans l'inspecteur, on lie les événements, et UIdeCraft génère un projet Cargo prêt à compiler. Comme dans Delphi, **votre code n'est jamais écrasé** : seuls les gestionnaires manquants sont ajoutés.

## Démarrer depuis les sources

```
cargo run --release -p uidecraft
```

Une fiche de démonstration (« Mon atelier CNC ») s'ouvre au démarrage. On peut aussi lancer `uidecraft chemin\vers\fiche.form`.

## Nouveautés (0.1.0 alpha)

- **Espace de travail façon Delphi 7** : Structure et Inspecteur à gauche, Palette à droite, Messages en bas. On tire la barre de titre d'un outil pour l'ancrer ailleurs : au centre d'un autre outil, il devient un **onglet en bas** ; en haut ou en bas d'un outil, il s'empile ; sur un bord de la fiche, il s'ancre de ce côté ; lâché ailleurs, il devient une **fenêtre séparée**, déplaçable sur tous les écrans. Double-clic sur la barre de titre : détacher / ré-ancrer. Bouton 📌 : ancrer où l'on veut, grouper en onglet. ✕ ou menu Affichage : masquer / afficher.
- **Espaces de travail nommés** (barre d'outils « Espace », comme les Bureaux de Delphi 7) : disposition des outils, fenêtres séparées et position de la fenêtre principale. La disposition en cours est restaurée au démarrage.
- **Options** (Outils > Options, Ctrl+,) sur le modèle de GraveoCraft : Général, Concepteur, Génération, Espaces de travail, Fichiers et dossiers (export / import de la configuration), Composants perso, Journal, Raccourcis, À propos.
- **Projet** (`<nom>.uideproj`, Projet > Options du projet, Ctrl+Maj+F11) : titre, description, icône, version, auteur, copyright, paquet Cargo, dépendance au runtime, console, release. Repris dans `Cargo.toml` et dans les ressources de l'exe (`build.rs`).
- Configuration rangée dans `%APPDATA%\FeBe\UIdeCraft` (`reglages.ron`, dossier `espaces`).

## Base de départ

- **Palette** : composants egui standard (Label, Button, Edit, Memo, CheckBox, RadioButton, ComboBox, ListBox, TrackBar, SpinEdit, ProgressBar, Image, Hyperlink, Separator), conteneurs (Panel, GroupBox, ScrollBox, PageControl / TabSheet, MainMenu, ToolBar, StatusBar), composants MakerCraft (Canvas2D, DRO, JogPad, GCodeConsole) et composants perso déclarés dans des fichiers `.toml`.
- **Concepteur WYSIWYG** : le rendu utilise la même bibliothèque que l'appli finale (`uidecraft-runtime`). Placement libre (Left, Top, Width, Height) et alignement VCL (alTop, alBottom, alLeft, alRight, alClient). Grille et magnétisme, poignées de redimensionnement, menu contextuel, annuler / rétablir, couper / copier / coller / dupliquer.
- **Inspecteur d'objets** : onglets Propriétés et Événements. Double-clic sur un composant ou bouton ⚡ : crée le gestionnaire avec un nom par défaut (`button1_click`).
- **Structure** : arborescence de la fiche.
- **Aperçu live (F9)** : la fiche tourne dans une vraie fenêtre ; elle suit les modifications de conception et le journal affiche chaque événement avec son argument et le gestionnaire qui le reçoit.
- **Génération (Ctrl+G)** et *Exécuter > Générer, compiler et lancer* (`cargo run` dans une console).

## Projet généré

| fichier | rôle | régénéré ? |
|---|---|---|
| `forms/<fiche>.form` | description de la fiche (le .dfm), en RON | toujours |
| `src/<fiche>_gen.rs` | aiguillage des événements, constantes de noms | toujours |
| `src/<fiche>.rs` | **votre code** : gestionnaires et variables | jamais écrasé |
| `src/main.rs` | démarrage | tant qu'il garde sa première ligne UIdeCraft |
| `Cargo.toml` | `[package]` et runtime | oui ; vos dépendances entre les repères sont conservées |
| `build.rs` | icône et version de l'exe | toujours |
| `<nom>.uideproj` | options du projet | à l'enregistrement |

Exemple de gestionnaire :

```rust
pub fn jog_pad1_jog(&mut self, host: &mut FormHost, arg: &str) {
    // arg = "X+;1"
    self.pos[0] += 1.0;
    host.set_dro(names::DRO1, &self.pos);
    host.append_line(names::CONSOLE1, "$J=G91 X1 F1000");
}
```

API principale de `FormHost` : `text`, `set_text`, `checked`, `set_checked`, `value`, `set_value`, `set_visible`, `set_enabled`, `append_line`, `set_dro`, `get` / `set` (toute propriété), `register_renderer` (rendu perso d'un type de composant).

## Composants perso

Déposer un fichier `.toml` dans `apps/uidecraft/components/`, à côté de l'exécutable (`components/`), ou dans le dossier `components/` d'un projet. Voir `apps/uidecraft/components/exemple.toml`. Les types de valeur sont déduits (booléen, entier, réel, `"#RRGGBB"` = couleur, tableau = liste de choix). Menu *Composants > Recharger*.

## Organisation du dépôt

- `crates/uidecraft-runtime` : modèle `.form`, catalogue des composants, rendu egui, `FormHost`, `run()`. À réutiliser dans MakerCraft et les autres outils.
- `crates/uidecraft-codegen` : génération du projet Cargo et fusion du code utilisateur.
- `apps/uidecraft` : l'IDE.

## Raccourcis

| touche | action |
|---|---|
| clic palette puis clic fiche | poser un composant (Maj : garder l'outil) |
| double-clic palette | ajouter dans le conteneur sélectionné |
| flèches / Ctrl+flèches | déplacer de 1 px / d'un pas de grille |
| Maj+flèches | redimensionner |
| Suppr, Ctrl+X/C/V, Ctrl+D | supprimer, couper, copier, coller, dupliquer |
| Ctrl+Z / Ctrl+Y | annuler / rétablir |
| Échap | annuler l'outil, ou sélectionner le parent |
| F9 | aperçu live |
| Ctrl+S, Ctrl+O, Ctrl+N, Ctrl+G | enregistrer, ouvrir, nouveau, générer |
