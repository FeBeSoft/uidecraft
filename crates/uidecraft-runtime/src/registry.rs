//! Catalogue des composants : palette du concepteur, propriétés par défaut, événements.

use crate::model::{Align, Component, Value};
use std::collections::BTreeMap;

/// Type d'éditeur à proposer dans l'inspecteur.
#[derive(Clone, Debug, PartialEq)]
pub enum PropKind {
    Text,
    /// Texte multiligne (une entrée par ligne pour les listes).
    MultiText,
    Bool,
    Int,
    Float,
    Color,
    /// Liste de choix fermée.
    Choice(Vec<String>),
}

#[derive(Clone, Debug)]
pub struct PropDef {
    pub name: String,
    pub kind: PropKind,
    pub default: Value,
    pub hint: String,
}

impl PropDef {
    fn new(name: &str, kind: PropKind, default: Value, hint: &str) -> Self {
        Self { name: name.into(), kind, default, hint: hint.into() }
    }
}

#[derive(Clone, Debug)]
pub struct EventDef {
    pub name: String,
    /// Signification de l'argument `arg` passé au gestionnaire.
    pub arg: String,
}

/// Description d'un type de composant.
#[derive(Clone, Debug)]
pub struct ComponentDef {
    pub kind: String,
    /// Onglet de palette : Standard, Conteneurs, MakerCraft, ou celui d'un plugin.
    pub category: String,
    pub description: String,
    pub container: bool,
    pub default_size: (f32, f32),
    pub default_align: Align,
    pub props: Vec<PropDef>,
    pub events: Vec<EventDef>,
    /// Couleur d'affichage pour les composants perso (rendus en substitut).
    pub color: Option<[u8; 4]>,
    /// Vrai pour un composant déclaré par un plugin .toml.
    pub custom: bool,
}

impl ComponentDef {
    pub fn prop(&self, name: &str) -> Option<&PropDef> {
        self.props.iter().find(|p| p.name == name)
    }

    /// Crée une instance avec les valeurs par défaut.
    pub fn instantiate(&self, name: String, left: f32, top: f32) -> Component {
        let props: BTreeMap<String, Value> = self
            .props
            .iter()
            .map(|p| {
                let v = match (&p.default, p.name.as_str()) {
                    (Value::Text(t), "Caption") if t == "$name" => Value::Text(name.clone()),
                    (v, _) => v.clone(),
                };
                (p.name.clone(), v)
            })
            .collect();
        Component {
            name,
            kind: self.kind.clone(),
            align: self.default_align,
            left,
            top,
            width: self.default_size.0,
            height: self.default_size.1,
            props,
            events: BTreeMap::new(),
            children: Vec::new(),
        }
    }
}

/// Propriétés communes à tous les composants.
pub fn common_props() -> Vec<PropDef> {
    vec![
        PropDef::new("Visible", PropKind::Bool, Value::Bool(true), "Affiché à l'exécution"),
        PropDef::new("Enabled", PropKind::Bool, Value::Bool(true), "Actif (sinon grisé)"),
        PropDef::new("Hint", PropKind::Text, Value::Text(String::new()), "Info-bulle"),
        PropDef::new("PopupMenu", PropKind::Text, Value::Text(String::new()), "Nom du PopupMenu ouvert au clic droit"),
    ]
}

#[derive(Clone, Debug, Default)]
pub struct Registry {
    defs: Vec<ComponentDef>,
}

fn t(s: &str) -> Value {
    Value::Text(s.into())
}
fn ev(name: &str, arg: &str) -> EventDef {
    EventDef { name: name.into(), arg: arg.into() }
}

impl Registry {
    pub fn builtin() -> Self {
        use PropKind::*;
        let mut r = Registry::default();
        let mut add = |kind: &str,
                       category: &str,
                       description: &str,
                       container: bool,
                       size: (f32, f32),
                       align: Align,
                       props: Vec<PropDef>,
                       events: Vec<EventDef>| {
            let mut all = props;
            all.extend(common_props());
            r.defs.push(ComponentDef {
                kind: kind.into(),
                category: category.into(),
                description: description.into(),
                container,
                default_size: size,
                default_align: align,
                props: all,
                events,
                color: None,
                custom: false,
            });
        };
        let p = PropDef::new;
        let change = || vec![ev("OnChange", "nouvelle valeur")];

        // --- Standard ---
        add(
            "Label",
            "Standard",
            "Texte statique",
            false,
            (80.0, 20.0),
            Align::None,
            vec![
                p("Caption", Text, t("$name"), "Texte affiché"),
                p("FontSize", Float, Value::Float(14.0), "Taille de police"),
                p("Bold", Bool, Value::Bool(false), "Gras"),
                p("Color", Color, Value::Color([0, 0, 0, 0]), "Couleur (transparent = thème)"),
            ],
            vec![ev("OnClick", "")],
        );
        add(
            "Button",
            "Standard",
            "Bouton poussoir",
            false,
            (90.0, 26.0),
            Align::None,
            vec![p("Caption", Text, t("$name"), "Texte du bouton")],
            vec![ev("OnClick", "")],
        );
        add(
            "Edit",
            "Standard",
            "Zone de saisie une ligne",
            false,
            (140.0, 24.0),
            Align::None,
            vec![
                p("Text", Text, t(""), "Contenu"),
                p("TextHint", Text, t(""), "Texte indicatif quand vide"),
                p("Password", Bool, Value::Bool(false), "Masquer la saisie"),
            ],
            vec![ev("OnChange", "nouveau texte"), ev("OnEnter", "texte validé par Entrée")],
        );
        add(
            "Memo",
            "Standard",
            "Zone de texte multiligne",
            false,
            (200.0, 100.0),
            Align::None,
            vec![
                p("Text", MultiText, t(""), "Contenu"),
                p("Monospace", Bool, Value::Bool(false), "Police à chasse fixe"),
                p("ReadOnly", Bool, Value::Bool(false), "Lecture seule"),
            ],
            change(),
        );
        add(
            "CheckBox",
            "Standard",
            "Case à cocher",
            false,
            (120.0, 22.0),
            Align::None,
            vec![p("Caption", Text, t("$name"), "Libellé"), p("Checked", Bool, Value::Bool(false), "Cochée")],
            change(),
        );
        add(
            "RadioButton",
            "Standard",
            "Bouton radio (exclusif dans un même Group)",
            false,
            (120.0, 22.0),
            Align::None,
            vec![
                p("Caption", Text, t("$name"), "Libellé"),
                p("Checked", Bool, Value::Bool(false), "Sélectionné"),
                p("Group", Text, t("groupe1"), "Les radios d'un même groupe s'excluent"),
            ],
            change(),
        );
        add(
            "ComboBox",
            "Standard",
            "Liste déroulante",
            false,
            (140.0, 24.0),
            Align::None,
            vec![
                p("Items", MultiText, t("Élément 1\nÉlément 2\nÉlément 3"), "Un élément par ligne"),
                p("ItemIndex", Int, Value::Int(0), "Élément sélectionné (-1 = aucun)"),
            ],
            vec![ev("OnChange", "texte de l'élément choisi")],
        );
        add(
            "ListBox",
            "Standard",
            "Liste d'éléments",
            false,
            (140.0, 110.0),
            Align::None,
            vec![
                p("Items", MultiText, t("Élément 1\nÉlément 2\nÉlément 3"), "Un élément par ligne"),
                p("ItemIndex", Int, Value::Int(-1), "Élément sélectionné (-1 = aucun)"),
            ],
            vec![ev("OnChange", "texte de l'élément choisi"), ev("OnDblClick", "texte de l'élément")],
        );
        add(
            "TrackBar",
            "Standard",
            "Curseur",
            false,
            (160.0, 22.0),
            Align::None,
            vec![
                p("Min", Float, Value::Float(0.0), "Minimum"),
                p("Max", Float, Value::Float(100.0), "Maximum"),
                p("Position", Float, Value::Float(50.0), "Valeur"),
                p("Decimals", Int, Value::Int(0), "Décimales"),
                p("Suffix", Text, t(""), "Unité affichée"),
            ],
            change(),
        );
        add(
            "SpinEdit",
            "Standard",
            "Valeur numérique à glisser / saisir",
            false,
            (90.0, 24.0),
            Align::None,
            vec![
                p("Value", Float, Value::Float(0.0), "Valeur"),
                p("Min", Float, Value::Float(-1000.0), "Minimum"),
                p("Max", Float, Value::Float(1000.0), "Maximum"),
                p("Increment", Float, Value::Float(1.0), "Pas"),
                p("Decimals", Int, Value::Int(0), "Décimales"),
                p("Suffix", Text, t(""), "Unité affichée"),
            ],
            change(),
        );
        add(
            "ProgressBar",
            "Standard",
            "Barre de progression",
            false,
            (160.0, 20.0),
            Align::None,
            vec![p("Position", Float, Value::Float(0.4), "Avancement de 0 à 1"), p("ShowText", Bool, Value::Bool(true), "Afficher le pourcentage")],
            vec![],
        );
        add(
            "Image",
            "Standard",
            "Image (png, jpg, bmp)",
            false,
            (120.0, 90.0),
            Align::None,
            vec![p("Path", Text, t(""), "Chemin du fichier image")],
            vec![ev("OnClick", "")],
        );
        add(
            "Hyperlink",
            "Standard",
            "Lien web",
            false,
            (140.0, 20.0),
            Align::None,
            vec![p("Caption", Text, t("fe-be.fr"), "Texte"), p("Url", Text, t("https://fe-be.fr"), "Adresse")],
            vec![],
        );
        add(
            "Separator",
            "Standard",
            "Trait de séparation",
            false,
            (160.0, 8.0),
            Align::None,
            vec![p("Vertical", Bool, Value::Bool(false), "Trait vertical")],
            vec![],
        );

        add(
            "ToggleButton",
            "Standard",
            "Bouton à bascule enfoncé / relâché (TToggleBox)",
            false,
            (100.0, 26.0),
            Align::None,
            vec![p("Caption", Text, t("$name"), "Texte du bouton"), p("Down", Bool, Value::Bool(false), "Enfoncé")],
            change(),
        );
        add(
            "RadioGroup",
            "Standard",
            "Cadre de boutons radio exclusifs (TRadioGroup)",
            false,
            (160.0, 110.0),
            Align::None,
            vec![
                p("Caption", Text, t("$name"), "Titre du cadre"),
                p("Items", MultiText, t("Option 1\nOption 2\nOption 3"), "Un choix par ligne"),
                p("ItemIndex", Int, Value::Int(0), "Choix sélectionné (-1 = aucun)"),
                p("Columns", Int, Value::Int(1), "Nombre de colonnes"),
            ],
            vec![ev("OnChange", "texte du choix")],
        );
        add(
            "MenuButton",
            "Standard",
            "Bouton qui déroule un menu",
            false,
            (110.0, 26.0),
            Align::None,
            vec![
                p("Caption", Text, t("$name"), "Texte du bouton"),
                p("Items", MultiText, t("Action 1\nAction 2\n-\nAction 3"), "Un élément par ligne (- = séparateur)"),
            ],
            vec![ev("OnItemClick", "texte de l'élément")],
        );
        add(
            "LinkLabel",
            "Standard",
            "Texte cliquable façon lien, qui déclenche un événement",
            false,
            (120.0, 20.0),
            Align::None,
            vec![p("Caption", Text, t("$name"), "Texte")],
            vec![ev("OnClick", "")],
        );

        add(
            "PopupMenu",
            "Standard",
            "Menu contextuel non visuel (TPopupMenu) : à nommer dans la propriété PopupMenu d'un composant",
            false,
            (28.0, 28.0),
            Align::None,
            vec![
                p(
                    "Items",
                    MultiText,
                    t("Couper\nCopier\nColler\n-\nPropriétés"),
                    "Un élément par ligne (- = séparateur, Menu>Élément = sous-menu, [x] devant = coché)",
                ),
                p("PopupComponent", Text, t(""), "Composant cliqué (rempli à l'ouverture)"),
            ],
            vec![ev("OnPopup", "composant cliqué"), ev("OnItemClick", "élément choisi (Menu/Élément pour un sous-menu)")],
        );

        // --- Supplément (Delphi : Additional, Lazarus : Additional / Misc) ---
        add(
            "IconButton",
            "Supplément",
            "Bouton avec icône (TBitBtn)",
            false,
            (110.0, 30.0),
            Align::None,
            vec![
                p("Caption", Text, t("$name"), "Texte du bouton"),
                p("Icon", Choice(crate::icons::NAMES.iter().map(|n| n.to_string()).collect()), t("save"), "Icône dessinée"),
                p("IconTop", Bool, Value::Bool(false), "Icône au-dessus du texte (sinon à gauche)"),
            ],
            vec![ev("OnClick", "")],
        );
        add(
            "SpeedButton",
            "Supplément",
            "Petit bouton plat d'icône, éventuellement à bascule (TSpeedButton)",
            false,
            (28.0, 28.0),
            Align::None,
            vec![
                p("Icon", Choice(crate::icons::NAMES.iter().map(|n| n.to_string()).collect()), t("grid"), "Icône dessinée"),
                p("AllowUp", Bool, Value::Bool(false), "Reste enfoncé au clic (bascule)"),
                p("Down", Bool, Value::Bool(false), "Enfoncé"),
                p("GroupIndex", Int, Value::Int(0), "Boutons d'un même groupe (> 0) exclusifs"),
            ],
            vec![ev("OnClick", "true / false (enfoncé)")],
        );
        add(
            "LabeledEdit",
            "Supplément",
            "Zone de saisie avec son libellé (TLabeledEdit)",
            false,
            (220.0, 24.0),
            Align::None,
            vec![
                p("Caption", Text, t("$name"), "Libellé"),
                p("LabelWidth", Float, Value::Float(100.0), "Largeur du libellé"),
                p("Text", Text, t(""), "Contenu"),
                p("TextHint", Text, t(""), "Texte indicatif quand vide"),
            ],
            vec![ev("OnChange", "nouveau texte"), ev("OnEnter", "texte validé par Entrée")],
        );
        add(
            "ColorButton",
            "Supplément",
            "Choix d'une couleur (TColorButton)",
            false,
            (60.0, 26.0),
            Align::None,
            vec![p("Color", Color, Value::Color([139, 92, 246, 255]), "Couleur choisie")],
            vec![ev("OnChange", "couleur #RRGGBBAA")],
        );
        add(
            "DatePicker",
            "Supplément",
            "Saisie d'une date jour / mois / année (TDateTimePicker)",
            false,
            (170.0, 24.0),
            Align::None,
            vec![p("Date", Text, t("2026-01-01"), "Date AAAA-MM-JJ")],
            vec![ev("OnChange", "date AAAA-MM-JJ")],
        );
        add(
            "Shape",
            "Supplément",
            "Forme géométrique (TShape)",
            false,
            (80.0, 60.0),
            Align::None,
            vec![
                p(
                    "Shape",
                    Choice(vec![
                        "Rectangle".into(),
                        "Rectangle arrondi".into(),
                        "Ellipse".into(),
                        "Cercle".into(),
                        "Carré".into(),
                        "Triangle".into(),
                        "Losange".into(),
                    ]),
                    t("Rectangle"),
                    "Forme",
                ),
                p("Brush", Color, Value::Color([139, 92, 246, 120]), "Remplissage"),
                p("Pen", Color, Value::Color([221, 214, 254, 255]), "Contour"),
                p("PenWidth", Float, Value::Float(1.5), "Épaisseur du contour"),
            ],
            vec![ev("OnClick", "")],
        );
        add(
            "Bevel",
            "Supplément",
            "Biseau / filet de décoration (TBevel)",
            false,
            (160.0, 60.0),
            Align::None,
            vec![
                p(
                    "Shape",
                    Choice(vec![
                        "Cadre".into(),
                        "Boîte".into(),
                        "Ligne haute".into(),
                        "Ligne basse".into(),
                        "Ligne gauche".into(),
                        "Ligne droite".into(),
                    ]),
                    t("Cadre"),
                    "Forme",
                ),
                p("Raised", Bool, Value::Bool(false), "En relief (sinon en creux)"),
            ],
            vec![],
        );

        add(
            "Splitter",
            "Supplément",
            "Séparateur à glisser (TSplitter) : à aligner du même côté, juste après le panneau à redimensionner",
            false,
            (6.0, 100.0),
            Align::Left,
            vec![p("MinSize", Float, Value::Float(30.0), "Taille minimale du panneau redimensionné")],
            vec![ev("OnMoved", "\"panneau;nouvelle taille\"")],
        );

        // --- Conteneurs ---
        add(
            "Panel",
            "Conteneurs",
            "Panneau (peut s'aligner : Top, Left, Client...)",
            true,
            (200.0, 120.0),
            Align::None,
            vec![
                p("Color", Color, Value::Color([0, 0, 0, 0]), "Fond (transparent = thème)"),
                p("Border", Bool, Value::Bool(true), "Bordure"),
                p("Padding", Float, Value::Float(4.0), "Marge intérieure"),
            ],
            vec![],
        );
        add("GroupBox", "Conteneurs", "Cadre avec titre", true, (200.0, 120.0), Align::None, vec![p("Caption", Text, t("$name"), "Titre")], vec![]);
        add(
            "ScrollBox",
            "Conteneurs",
            "Zone défilante",
            true,
            (200.0, 150.0),
            Align::None,
            vec![
                p("ContentWidth", Float, Value::Float(400.0), "Largeur du contenu"),
                p("ContentHeight", Float, Value::Float(400.0), "Hauteur du contenu"),
            ],
            vec![],
        );
        add(
            "PageControl",
            "Conteneurs",
            "Onglets : y déposer des TabSheet",
            true,
            (300.0, 200.0),
            Align::None,
            vec![p("ActivePage", Int, Value::Int(0), "Onglet affiché")],
            vec![ev("OnChange", "index de l'onglet")],
        );
        add(
            "TabSheet",
            "Conteneurs",
            "Page d'un PageControl",
            true,
            (300.0, 170.0),
            Align::Client,
            vec![p("Caption", Text, t("$name"), "Titre de l'onglet")],
            vec![],
        );
        add(
            "MainMenu",
            "Conteneurs",
            "Barre de menus",
            false,
            (300.0, 24.0),
            Align::Top,
            vec![p(
                "Items",
                MultiText,
                t("Fichier|Nouveau;Ouvrir;-;Quitter\nAide|À propos"),
                "Une ligne par menu : Titre|Élément;Élément;- (séparateur)",
            )],
            vec![ev("OnItemClick", "\"Menu/Élément\"")],
        );
        add(
            "ToolBar",
            "Conteneurs",
            "Barre d'outils",
            false,
            (300.0, 30.0),
            Align::Top,
            vec![p("Buttons", Text, t("Nouveau;Ouvrir;Enregistrer;|;Aide"), "Boutons séparés par ; (| = séparateur)")],
            vec![ev("OnButtonClick", "libellé du bouton")],
        );
        add(
            "StatusBar",
            "Conteneurs",
            "Barre d'état",
            false,
            (300.0, 22.0),
            Align::Bottom,
            vec![p("Panels", Text, t("Prêt;X 0.000  Y 0.000"), "Cases séparées par ;")],
            vec![],
        );

        add(
            "Expander",
            "Conteneurs",
            "Panneau repliable avec en-tête (CollapsingHeader, TExpandPanel)",
            true,
            (220.0, 140.0),
            Align::None,
            vec![p("Caption", Text, t("$name"), "Titre"), p("Expanded", Bool, Value::Bool(true), "Déplié")],
            vec![ev("OnChange", "true / false (déplié)")],
        );

        // --- Listes et données ---
        add(
            "CheckListBox",
            "Listes et données",
            "Liste d'éléments à cocher (TCheckListBox)",
            false,
            (160.0, 110.0),
            Align::None,
            vec![
                p("Items", MultiText, t("Élément 1\nÉlément 2\nÉlément 3"), "Un élément par ligne"),
                p("Checked", Text, t("0"), "Index des éléments cochés séparés par ;"),
            ],
            vec![ev("OnChange", "\"index;true/false\"")],
        );
        add(
            "TreeView",
            "Listes et données",
            "Arborescence (TTreeView)",
            false,
            (180.0, 160.0),
            Align::None,
            vec![
                p("Items", MultiText, t("Projet\n  Fiches\n    main_form\n  Ressources\n    icone.ico"), "Un nœud par ligne, 2 espaces par niveau"),
                p("Selected", Text, t(""), "Chemin(s) sélectionné(s) A/B/C, séparés par ; en multi-sélection"),
                p("MultiSelect", Bool, Value::Bool(false), "Ctrl+clic / Maj+clic pour sélectionner plusieurs nœuds"),
            ],
            vec![ev("OnChange", "chemin(s) A/B/C"), ev("OnDblClick", "chemin A/B/C (ou Entrée)")],
        );
        add(
            "StringGrid",
            "Listes et données",
            "Tableau de cellules (TStringGrid)",
            false,
            (260.0, 140.0),
            Align::None,
            vec![
                p("Columns", Text, t("N°;Outil;Diamètre"), "Titres de colonnes séparés par ;"),
                p("Rows", MultiText, t("1;Fraise 2 dents;3\n2;Fraise 1 dent;2\n3;Foret;1.5"), "Une ligne par rangée, cellules séparées par ;"),
                p("Editable", Bool, Value::Bool(false), "Cellules modifiables"),
                p("Striped", Bool, Value::Bool(true), "Rangées alternées"),
                p("Row", Int, Value::Int(-1), "Rangée sélectionnée (-1 = aucune)"),
            ],
            vec![ev("OnSelect", "index de la rangée"), ev("OnCellChange", "\"rangée;colonne;texte\"")],
        );
        add(
            "Chart",
            "Listes et données",
            "Courbe ou histogramme simple (TChart)",
            false,
            (260.0, 150.0),
            Align::None,
            vec![
                p("Kind", Choice(vec!["Courbe".into(), "Histogramme".into(), "Points".into()]), t("Courbe"), "Type de graphique"),
                p("Values", Text, t("3;5;4;8;6;9;7"), "Valeurs séparées par ;"),
                p("Title", Text, t(""), "Titre"),
                p("Min", Float, Value::Float(0.0), "Minimum de l'axe (si non automatique)"),
                p("Max", Float, Value::Float(10.0), "Maximum de l'axe (si non automatique)"),
                p("AutoScale", Bool, Value::Bool(true), "Échelle automatique"),
                p("Color", Color, Value::Color([139, 92, 246, 255]), "Couleur de la série"),
            ],
            vec![ev("OnClick", "index du point le plus proche")],
        );

        // --- Éditeurs ---
        add(
            "CodeEditor",
            "Éditeurs",
            "Éditeur de code avec coloration (G-code, Rust) et numéros de ligne",
            false,
            (320.0, 200.0),
            Align::None,
            vec![
                p(
                    "Text",
                    MultiText,
                    t(
                        "(Exemple FeBe)\nG21 G90 ; mm, absolu\nG0 Z5\nG0 X10 Y10\nM3 S12000\nG1 Z-1 F300\nG1 X60 F800\nG2 X60 Y40 I0 J15\nG0 Z5\nM5\nM30",
                    ),
                    "Contenu",
                ),
                p("Language", Choice(vec!["G-code".into(), "Rust".into(), "Texte".into()]), t("G-code"), "Coloration syntaxique"),
                p("LineNumbers", Bool, Value::Bool(true), "Numéros de ligne"),
                p("ReadOnly", Bool, Value::Bool(false), "Lecture seule"),
                p("FontSize", Float, Value::Float(13.0), "Taille de police"),
                p("HighlightLine", Int, Value::Int(0), "Ligne surlignée (ligne en cours d'envoi, 0 = aucune)"),
            ],
            vec![ev("OnChange", "nouveau texte"), ev("OnLineClick", "numéro de ligne (clic dans la marge)")],
        );
        add(
            "HexView",
            "Éditeurs",
            "Afficheur / éditeur hexadécimal (mémoire, puce, fichier binaire)",
            false,
            (600.0, 200.0),
            Align::None,
            vec![
                p(
                    "Data",
                    MultiText,
                    t("46 65 42 65 20 55 49 64 65 43 72 61 66 74 00 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E 0F FF 7F 41 42 43"),
                    "Octets en hexadécimal séparés par des espaces",
                ),
                p("BytesPerRow", Int, Value::Int(16), "Octets par ligne"),
                p("BaseAddress", Int, Value::Int(0), "Adresse du premier octet"),
                p("Editable", Bool, Value::Bool(false), "Modification au clavier (0-9, A-F)"),
                p("ShowAscii", Bool, Value::Bool(true), "Colonne ASCII"),
                p("Selected", Int, Value::Int(-1), "Octet sélectionné (index, -1 = aucun)"),
            ],
            vec![ev("OnSelect", "index de l'octet"), ev("OnChange", "\"index;valeur hexa\"")],
        );

        // --- Système ---
        add(
            "Timer",
            "Système",
            "Minuterie non visuelle : déclenche OnTimer à intervalle régulier (TTimer)",
            false,
            (28.0, 28.0),
            Align::None,
            vec![p("Interval", Int, Value::Int(1000), "Période en millisecondes")],
            vec![ev("OnTimer", "")],
        );
        add(
            "Spinner",
            "Système",
            "Indicateur d'activité tournant",
            false,
            (24.0, 24.0),
            Align::None,
            vec![p("Running", Bool, Value::Bool(true), "Animé")],
            vec![],
        );

        // --- Dialogues (non visuels : host.execute("Nom") puis OnClose / OnCancel) ---
        add(
            "OpenDialog",
            "Dialogues",
            "Choix d'un fichier à ouvrir (TOpenDialog). host.execute(\"OpenDialog1\") ; résultat dans OnClose",
            false,
            (28.0, 28.0),
            Align::None,
            vec![
                p("Title", Text, t("Ouvrir"), "Titre de la fenêtre"),
                p("Filter", MultiText, t("G-code|nc;gcode;ngc;tap\nTous les fichiers|*"), "Un filtre par ligne : Nom|ext;ext (* = tout)"),
                p("InitialDir", Text, t(""), "Dossier de départ"),
                p("FileName", Text, t(""), "Fichier choisi (rempli après OnClose)"),
                p("MultiSelect", Bool, Value::Bool(false), "Plusieurs fichiers (séparés par ;)"),
            ],
            vec![ev("OnClose", "chemin(s) choisi(s), séparés par ;"), ev("OnCancel", "")],
        );
        add(
            "SaveDialog",
            "Dialogues",
            "Choix d'un fichier où enregistrer (TSaveDialog). host.execute(\"SaveDialog1\")",
            false,
            (28.0, 28.0),
            Align::None,
            vec![
                p("Title", Text, t("Enregistrer sous"), "Titre de la fenêtre"),
                p("Filter", MultiText, t("G-code|nc;gcode;ngc;tap\nTous les fichiers|*"), "Un filtre par ligne : Nom|ext;ext (* = tout)"),
                p("InitialDir", Text, t(""), "Dossier de départ"),
                p("FileName", Text, t("sans_nom.nc"), "Nom proposé, puis fichier choisi"),
            ],
            vec![ev("OnClose", "chemin choisi"), ev("OnCancel", "")],
        );
        add(
            "SelectDirDialog",
            "Dialogues",
            "Choix d'un dossier (TSelectDirectoryDialog). host.execute(\"SelectDirDialog1\")",
            false,
            (28.0, 28.0),
            Align::None,
            vec![
                p("Title", Text, t("Choisir un dossier"), "Titre de la fenêtre"),
                p("InitialDir", Text, t(""), "Dossier de départ"),
                p("FileName", Text, t(""), "Dossier choisi (rempli après OnClose)"),
            ],
            vec![ev("OnClose", "dossier choisi"), ev("OnCancel", "")],
        );
        add(
            "MessageDialog",
            "Dialogues",
            "Boîte de message modale (MessageDlg). host.execute(\"MessageDialog1\") ; bouton cliqué dans OnClose",
            false,
            (28.0, 28.0),
            Align::None,
            vec![
                p("Title", Text, t("Information"), "Titre"),
                p("Message", MultiText, t("Opération terminée."), "Texte du message"),
                p("Kind", Choice(vec!["Information".into(), "Avertissement".into(), "Erreur".into(), "Question".into()]), t("Information"), "Icône"),
                p("Buttons", Choice(vec!["OK".into(), "OK;Annuler".into(), "Oui;Non".into(), "Oui;Non;Annuler".into()]), t("OK"), "Boutons proposés"),
            ],
            vec![ev("OnClose", "texte du bouton cliqué")],
        );

        // --- MakerCraft ---
        add(
            "Canvas2D",
            "MakerCraft",
            "Zone de dessin 2D avec grille et axes",
            false,
            (300.0, 220.0),
            Align::None,
            vec![
                p("GridStep", Float, Value::Float(10.0), "Pas de grille (mm)"),
                p("Zoom", Float, Value::Float(2.0), "Pixels par mm"),
                p("ShowAxes", Bool, Value::Bool(true), "Afficher les axes"),
                p("Background", Color, Value::Color([24, 22, 34, 255]), "Fond"),
            ],
            vec![ev("OnClick", "\"x;y\" en mm"), ev("OnMouseMove", "\"x;y\" en mm")],
        );
        add(
            "DRO",
            "MakerCraft",
            "Afficheur de cotes (Digital Read Out)",
            false,
            (180.0, 96.0),
            Align::None,
            vec![
                p("Axes", Text, t("X;Y;Z"), "Axes séparés par ;"),
                p("Values", Text, t("0;0;0"), "Valeurs séparées par ;"),
                p("Decimals", Int, Value::Int(3), "Décimales"),
                p("Units", Choice(vec!["mm".into(), "in".into()]), t("mm"), "Unité"),
            ],
            vec![ev("OnZero", "axe remis à zéro")],
        );
        add(
            "JogPad",
            "MakerCraft",
            "Pavé de déplacement manuel XY + Z",
            false,
            (200.0, 150.0),
            Align::None,
            vec![
                p("Steps", Text, t("0.1;1;10"), "Pas proposés séparés par ;"),
                p("StepIndex", Int, Value::Int(1), "Pas sélectionné"),
                p("ShowZ", Bool, Value::Bool(true), "Boutons Z"),
            ],
            vec![ev("OnJog", "\"X+;1\" (axe+sens;pas)"), ev("OnHome", "")],
        );
        add(
            "GCodeConsole",
            "MakerCraft",
            "Console G-code (journal + saisie)",
            false,
            (300.0, 160.0),
            Align::None,
            vec![p("Lines", MultiText, t("Grbl 1.1h ['$' for help]\nok"), "Journal"), p("MaxLines", Int, Value::Int(500), "Lignes conservées")],
            vec![ev("OnCommand", "commande saisie")],
        );
        add(
            "Gauge",
            "MakerCraft",
            "Jauge à aiguille, arc ou barre (TGauge) : charge broche, vitesse...",
            false,
            (140.0, 110.0),
            Align::None,
            vec![
                p(
                    "Kind",
                    Choice(vec!["Aiguille".into(), "Arc".into(), "Anneau".into(), "Barre horizontale".into(), "Barre verticale".into()]),
                    t("Aiguille"),
                    "Style",
                ),
                p("Min", Float, Value::Float(0.0), "Minimum"),
                p("Max", Float, Value::Float(100.0), "Maximum"),
                p("Value", Float, Value::Float(65.0), "Valeur affichée"),
                p("Warning", Float, Value::Float(70.0), "Seuil d'attention (orange)"),
                p("Critical", Float, Value::Float(90.0), "Seuil critique (rouge)"),
                p("ShowScale", Bool, Value::Bool(true), "Graduations chiffrées"),
                p("Caption", Text, t("%"), "Unité / légende"),
                p("Decimals", Int, Value::Int(0), "Décimales"),
            ],
            vec![],
        );
        add(
            "Knob",
            "MakerCraft",
            "Bouton rotatif à tourner à la souris (AngleSelector, TKnob)",
            false,
            (80.0, 90.0),
            Align::None,
            vec![
                p("Min", Float, Value::Float(0.0), "Minimum"),
                p("Max", Float, Value::Float(100.0), "Maximum"),
                p("Position", Float, Value::Float(25.0), "Valeur"),
                p("Decimals", Int, Value::Int(0), "Décimales"),
                p("Caption", Text, t("$name"), "Légende sous le bouton"),
                p("Style", Choice(vec!["Aiguille".into(), "Point".into(), "Arc".into()]), t("Aiguille"), "Style de l'indicateur"),
                p("Turns", Float, Value::Float(0.75), "Course en tours (0.75 = 270°, 2.5 = multi-tours)"),
                p("Step", Float, Value::Float(0.0), "Pas d'accrochage (0 = continu)"),
                p("Logarithmic", Bool, Value::Bool(false), "Échelle logarithmique (Min > 0)"),
                p("Default", Float, Value::Float(25.0), "Valeur rétablie par double-clic"),
            ],
            change(),
        );
        add(
            "Led",
            "MakerCraft",
            "Voyant lumineux (état machine, alarme, broche...)",
            false,
            (110.0, 22.0),
            Align::None,
            vec![
                p("Caption", Text, t("$name"), "Libellé"),
                p("State", Bool, Value::Bool(true), "Allumé"),
                p("OnColor", Color, Value::Color([90, 220, 110, 255]), "Couleur allumé"),
                p("Blink", Bool, Value::Bool(false), "Clignote quand allumé"),
            ],
            vec![ev("OnClick", "")],
        );
        r
    }

    pub fn defs(&self) -> &[ComponentDef] {
        &self.defs
    }

    pub fn get(&self, kind: &str) -> Option<&ComponentDef> {
        self.defs.iter().find(|d| d.kind == kind)
    }

    /// Ajoute ou remplace une définition (plugins).
    pub fn register(&mut self, def: ComponentDef) {
        if let Some(d) = self.defs.iter_mut().find(|d| d.kind == def.kind) {
            *d = def;
        } else {
            self.defs.push(def);
        }
    }

    /// Catégories dans l'ordre d'apparition.
    pub fn categories(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for d in &self.defs {
            if !out.contains(&d.category) {
                out.push(d.category.clone());
            }
        }
        out
    }
}
