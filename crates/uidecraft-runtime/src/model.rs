//! Modèle d'une fiche UIdeCraft (équivalent du .dfm de Delphi), sérialisé en RON.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Version du format de fichier .form.
pub const FORM_FORMAT_VERSION: u32 = 1;

/// Alignement d'un composant dans son conteneur, comme la propriété `Align` de la VCL.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Align {
    /// Placement libre (Left / Top / Width / Height).
    #[default]
    None,
    Top,
    Bottom,
    Left,
    Right,
    /// Occupe tout l'espace restant.
    Client,
}

impl Align {
    pub const ALL: [Align; 6] = [Align::None, Align::Top, Align::Bottom, Align::Left, Align::Right, Align::Client];

    pub fn label(self) -> &'static str {
        match self {
            Align::None => "alNone",
            Align::Top => "alTop",
            Align::Bottom => "alBottom",
            Align::Left => "alLeft",
            Align::Right => "alRight",
            Align::Client => "alClient",
        }
    }
}

/// Valeur d'une propriété.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    /// Couleur RVBA.
    Color([u8; 4]),
}

impl Value {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            Value::Int(i) => Some(*i != 0),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Int(i) => Some(*i as f64),
            Value::Float(f) => Some(*f),
            Value::Text(t) => t.trim().replace(',', ".").parse().ok(),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i),
            Value::Float(f) => Some(f.round() as i64),
            Value::Bool(b) => Some(i64::from(*b)),
            Value::Text(t) => t.trim().parse().ok(),
            Value::Color(_) => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Text(t) => Some(t),
            _ => None,
        }
    }
    pub fn as_color(&self) -> Option<[u8; 4]> {
        match self {
            Value::Color(c) => Some(*c),
            _ => None,
        }
    }
    /// Représentation texte (pour l'inspecteur et la génération de code).
    pub fn display(&self) -> String {
        match self {
            Value::Bool(b) => b.to_string(),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => format!("{f}"),
            Value::Text(t) => t.clone(),
            Value::Color([r, g, b, a]) => format!("#{r:02X}{g:02X}{b:02X}{a:02X}"),
        }
    }
}

/// Un composant posé sur la fiche (bouton, panneau, ...).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Component {
    /// Nom unique dans la fiche (identifiant Rust valide), ex. `Button1`.
    pub name: String,
    /// Type de composant, ex. `Button`, `Panel`, ou un type déclaré par un plugin.
    pub kind: String,
    #[serde(default)]
    pub align: Align,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    /// Propriétés spécifiques (Caption, Text, Checked, ...).
    #[serde(default)]
    pub props: BTreeMap<String, Value>,
    /// Événement -> nom du gestionnaire Rust, ex. `OnClick` -> `button1_click`.
    #[serde(default)]
    pub events: BTreeMap<String, String>,
    /// Composants enfants (pour les conteneurs).
    #[serde(default)]
    pub children: Vec<Component>,
}

impl Component {
    pub fn prop(&self, key: &str) -> Option<&Value> {
        self.props.get(key)
    }
    pub fn text(&self, key: &str) -> String {
        self.props
            .get(key)
            .map(|v| match v {
                Value::Text(t) => t.clone(),
                other => other.display(),
            })
            .unwrap_or_default()
    }
    pub fn bool(&self, key: &str, default: bool) -> bool {
        self.props.get(key).and_then(Value::as_bool).unwrap_or(default)
    }
    pub fn f64(&self, key: &str, default: f64) -> f64 {
        self.props.get(key).and_then(Value::as_f64).unwrap_or(default)
    }
    pub fn i64(&self, key: &str, default: i64) -> i64 {
        self.props.get(key).and_then(Value::as_i64).unwrap_or(default)
    }
    pub fn color(&self, key: &str) -> Option<[u8; 4]> {
        self.props.get(key).and_then(Value::as_color)
    }
    pub fn set(&mut self, key: &str, value: Value) {
        self.props.insert(key.to_owned(), value);
    }

    /// Parcours en profondeur (préfixe).
    pub fn walk<'a>(&'a self, f: &mut dyn FnMut(&'a Component)) {
        f(self);
        for c in &self.children {
            c.walk(f);
        }
    }
}

/// Thème de la fiche à l'exécution.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FormTheme {
    #[default]
    Sombre,
    Clair,
}

/// Une fiche complète (fenêtre).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Form {
    #[serde(default = "default_version")]
    pub version: u32,
    /// Nom de la fiche (type Rust), ex. `MainForm`.
    pub name: String,
    /// Titre de la fenêtre.
    pub caption: String,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub theme: FormTheme,
    #[serde(default)]
    pub events: BTreeMap<String, String>,
    #[serde(default)]
    pub children: Vec<Component>,
}

fn default_version() -> u32 {
    FORM_FORMAT_VERSION
}

impl Default for Form {
    fn default() -> Self {
        Self {
            version: FORM_FORMAT_VERSION,
            name: "MainForm".into(),
            caption: "Ma fiche".into(),
            width: 640.0,
            height: 420.0,
            theme: FormTheme::Sombre,
            events: BTreeMap::new(),
            children: Vec::new(),
        }
    }
}

/// Chemin d'un composant dans l'arbre : indices successifs dans `children`.
pub type Path = Vec<usize>;

impl Form {
    pub fn from_ron(src: &str) -> Result<Self, ron::error::SpannedError> {
        ron::from_str(src)
    }

    pub fn to_ron(&self) -> Result<String, ron::Error> {
        let cfg = ron::ser::PrettyConfig::new().depth_limit(64).indentor("  ".to_owned()).struct_names(false);
        ron::ser::to_string_pretty(self, cfg)
    }

    pub fn get(&self, path: &[usize]) -> Option<&Component> {
        let (first, rest) = path.split_first()?;
        let mut c = self.children.get(*first)?;
        for i in rest {
            c = c.children.get(*i)?;
        }
        Some(c)
    }

    pub fn get_mut(&mut self, path: &[usize]) -> Option<&mut Component> {
        let (first, rest) = path.split_first()?;
        let mut c = self.children.get_mut(*first)?;
        for i in rest {
            c = c.children.get_mut(*i)?;
        }
        Some(c)
    }

    /// Liste des enfants d'un conteneur (chemin vide = la fiche elle-même).
    pub fn children_mut(&mut self, path: &[usize]) -> Option<&mut Vec<Component>> {
        if path.is_empty() { Some(&mut self.children) } else { self.get_mut(path).map(|c| &mut c.children) }
    }

    pub fn remove(&mut self, path: &[usize]) -> Option<Component> {
        let (last, parent) = path.split_last()?;
        let list = self.children_mut(parent)?;
        (*last < list.len()).then(|| list.remove(*last))
    }

    /// Recherche par nom ; renvoie le chemin.
    pub fn find(&self, name: &str) -> Option<Path> {
        fn rec(list: &[Component], name: &str, path: &mut Path) -> bool {
            for (i, c) in list.iter().enumerate() {
                path.push(i);
                if c.name == name || rec(&c.children, name, path) {
                    return true;
                }
                path.pop();
            }
            false
        }
        let mut p = Vec::new();
        rec(&self.children, name, &mut p).then_some(p)
    }

    pub fn component(&self, name: &str) -> Option<&Component> {
        self.find(name).and_then(|p| self.get(&p))
    }

    pub fn component_mut(&mut self, name: &str) -> Option<&mut Component> {
        let p = self.find(name)?;
        self.get_mut(&p)
    }

    /// Tous les composants (parcours en profondeur).
    pub fn all(&self) -> Vec<&Component> {
        let mut out = Vec::new();
        for c in &self.children {
            c.walk(&mut |x| out.push(x));
        }
        out
    }

    /// Nom libre de la forme `<Kind><n>`.
    pub fn unique_name(&self, kind: &str) -> String {
        let names: std::collections::HashSet<String> = self.all().iter().map(|c| c.name.clone()).collect();
        (1..).map(|n| format!("{kind}{n}")).find(|n| !names.contains(n)).unwrap_or_else(|| kind.to_owned())
    }
}

/// Vrai si `s` est un identifiant Rust utilisable comme nom de composant.
pub fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// `Button1` -> `button1`, `MainForm` -> `main_form`, `OnClick` -> `on_click`.
pub fn snake_case(s: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let prev_lower = i > 0 && (chars[i - 1].is_ascii_lowercase());
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            let prev_upper = i > 0 && chars[i - 1].is_ascii_uppercase();
            if i > 0 && (prev_lower || (prev_upper && next_lower)) && !out.ends_with('_') {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// Nom de gestionnaire par défaut : `Button1` + `OnClick` -> `button1_click`.
pub fn default_handler_name(component: &str, event: &str) -> String {
    let ev = event.strip_prefix("On").unwrap_or(event);
    format!("{}_{}", snake_case(component), snake_case(ev))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake() {
        assert_eq!(snake_case("MainForm"), "main_form");
        assert_eq!(snake_case("Button1"), "button1");
        assert_eq!(snake_case("DROAxes"), "dro_axes");
        assert_eq!(default_handler_name("Button1", "OnClick"), "button1_click");
        assert_eq!(default_handler_name("JogPad1", "OnJog"), "jog_pad1_jog");
    }

    #[test]
    fn roundtrip() {
        let mut f = Form::default();
        f.children.push(Component {
            name: "Button1".into(),
            kind: "Button".into(),
            align: Align::None,
            left: 8.0,
            top: 8.0,
            width: 90.0,
            height: 26.0,
            props: [("Caption".to_string(), Value::Text("OK".into()))].into(),
            events: [("OnClick".to_string(), "button1_click".to_string())].into(),
            children: vec![],
        });
        let s = f.to_ron().unwrap_or_default();
        let g = Form::from_ron(&s).ok();
        assert_eq!(Some(f), g);
    }
}
