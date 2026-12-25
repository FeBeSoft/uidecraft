<p align="center">
  <img src="images/icone.png" alt="UIdeCraft" width="128">
</p>

<h1 align="center">UIdeCraft</h1>

<p align="center">
  <b>Concepteur d'interfaces egui façon Delphi : on dessine la fiche, le code Rust suit.</b><br>
  <i>Delphi-style WYSIWYG form designer for egui: draw the form, the Rust code follows.</i>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/statut-alpha-orange" alt="Statut : alpha">
  <img src="https://img.shields.io/badge/Rust-egui-blue" alt="Rust / egui">
  <img src="https://img.shields.io/badge/licence-GPL--3.0-green" alt="GPL-3.0">
</p>

<p align="center">
  <img src="images/banniere.jpg" alt="UIdeCraft" width="800">
</p>

## Présentation / Overview

UIdeCraft reprend l'esprit de Delphi pour les interfaces **egui** :

- un **concepteur** de fiches par glisser-déposer, avec palette de composants
- un **inspecteur** de propriétés
- un **aperçu en direct**
- un fichier de fiche (.form) et du code généré qui **préserve le code écrit à la main**

Il sert à concevoir les interfaces des logiciels FeBe (MakerCraft, Isel Jog, c2d_to_nc...).

*UIdeCraft brings the Delphi workflow to egui: drag-and-drop form designer, property inspector, live preview, and generated code that keeps your hand-written code intact.*

## Télécharger / Download

La première version, **0.1.0 alpha**, est dans les [Releases](https://github.com/FeBeSoft/uidecraft/releases) : un zip pour Windows 64 bits, sans installation. Dézippez tout le dossier et lancez `uidecraft.exe`. L'exe n'est pas signé, Windows peut afficher un avertissement au premier lancement.

C'est une alpha, faite pour essayer l'outil et donner son avis. Le format des fiches peut encore changer : gardez une copie de vos projets. L'interface est en français seulement, et la fiche ne suit pas encore le thème clair ou sombre de l'IDE.

*First alpha, Windows 64-bit, no installer, unsigned. The form format may still change, and the interface is in French only for now.*

## Compiler / Build

Il faut [Rust](https://rustup.rs) et, sous Windows, les outils C++ de Visual Studio. C'est aussi ce qu'il faut pour compiler les projets générés.

```
cargo run --release -p uidecraft
```

Le [guide](docs/guide.md) décrit l'espace de travail, les projets générés, les composants perso et les raccourcis.

## Liens / Links

- Site : [uidecraft.fe-be.fr](https://uidecraft.fe-be.fr)
- Contact : uidecraft@fe-be.fr
- Soutien / Support : [Patreon FeBeSoft](https://www.patreon.com/c/FeBeSoft) (le logiciel est et restera gratuit / the software is and will remain free)

## Licence / License

UIdeCraft est sous GPL-3.0 ou ultérieure. La bibliothèque `uidecraft-runtime`, intégrée aux applis que vous créez, est sous MIT ou Apache-2.0, au choix : vous diffusez vos applis sous la licence que vous voulez, et le code généré vous appartient.

*UIdeCraft is GPL-3.0-or-later. The `uidecraft-runtime` library linked into your apps is MIT or Apache-2.0, so you may license your own apps as you like.*

## Remerciements / Credits

Merci à tous ceux dont le travail a rendu UIdeCraft possible / Thanks to everyone whose work made UIdeCraft possible:

- Emil Ernerfeldt et les contributeurs d'[egui / eframe](https://github.com/emilk/egui)
- les auteurs d'egui-rad-builder, première idée de concepteur visuel pour egui
- Borland et l'équipe de Delphi 7, dont l'environnement reste un modèle
- l'équipe de [Lazarus](https://www.lazarus-ide.org), qui fait vivre cet esprit en logiciel libre
- les équipes de Rust, serde, RON, toml et rfd

---

<p align="center">Un projet <a href="https://fe-be.fr">FeBe</a> - logiciels libres pour makers</p>
