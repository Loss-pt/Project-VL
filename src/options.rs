//! Options des véhicules de Transport Manager (usine, atelier, SAEIV, girouettes, billettique, personnalisation).
//! Les valeurs viennent des écrans du jeu ; les images du jeu seront branchées dans `image`.

use std::collections::BTreeMap;

pub enum Kind {
    /// Un seul choix dans une liste (saisie libre possible).
    Single(&'static [&'static str]),
    /// Plusieurs cases à cocher.
    Multi(&'static [&'static str]),
    /// Texte libre (ex. contenu d'une girouette).
    Text(&'static str),
    /// Choix dépendant d'un autre champ (couleurs d'un tissu ou d'un revêtement de sol).
    Linked { parent: &'static str },
}

pub struct Field { pub key: &'static str, pub label: &'static str, pub kind: Kind }
pub struct Section { pub title: &'static str, pub fields: &'static [Field] }

const OUI_NON: &[&str] = &["Oui", "Non"];

pub const SECTIONS: &[Section] = &[
    Section { title: "Option d'usine", fields: &[
        Field { key: "agenouillement", label: "Agenouillement", kind: Kind::Single(OUI_NON) },
        Field { key: "ufr", label: "Emplacement UFR", kind: Kind::Single(OUI_NON) },
        Field { key: "plateforme", label: "Plateforme rétractable", kind: Kind::Single(&["Non", "Manuelle"]) },
        Field { key: "clim", label: "Climatisation", kind: Kind::Single(&["Non", "Ventilation renforcée"]) },
        Field { key: "portes_type", label: "Portes", kind: Kind::Single(&["2 portes pneumatiques"]) },
        Field { key: "precablage", label: "Pré câblage self-service", kind: Kind::Single(OUI_NON) },
        Field { key: "vitre_anti", label: "Vitre anti-agression", kind: Kind::Single(OUI_NON) },
        Field { key: "vitres_teintees", label: "Vitres teintées", kind: Kind::Single(OUI_NON) },
        Field { key: "baies_basses", label: "Baies basses", kind: Kind::Single(OUI_NON) },
    ] },
    Section { title: "Option d'atelier", fields: &[
        Field { key: "atelier", label: "Équipements", kind: Kind::Multi(&[
            "Balise priorité de feu", "Boutons self-service", "Boutons arrêts demandés supplémentaires", "Caméra de vidéo-protection",
            "Panneau de pub arrière", "Panneau de pub avant", "Panneau de pub latéral", "Éthylotest anti-démarrage", "Radio FM", "Wifi", "Ports USB"]) },
    ] },
    Section { title: "Option SAEIV", fields: &[
        Field { key: "saeiv", label: "Équipements", kind: Kind::Multi(&["Bandeau lumineux", "Écran TFT", "Haut-parleurs", "Pupitre conducteur", "Téléphone radio"]) },
    ] },
    Section { title: "Girouettes", fields: &[
        Field { key: "giro_avant", label: "Avant", kind: Kind::Text("ex. 3 CAMPUS M. GAUTIER") },
        Field { key: "giro_lateral", label: "Latéral", kind: Kind::Text("ex. 3 CAMPUS M. GAUTIER") },
        Field { key: "giro_arriere", label: "Arrière", kind: Kind::Text("Pas de girouette") },
    ] },
    Section { title: "Billettiques", fields: &[
        Field { key: "billettique", label: "Équipements", kind: Kind::Multi(&["Oblitérateur"]) },
    ] },
    Section { title: "Personnalisation", fields: &[
        Field { key: "siege", label: "Siège", kind: Kind::Single(&["Type 1", "Type 2", "Type 3", "Type 4"]) },
        Field { key: "tissu", label: "Revêtement de siège", kind: Kind::Single(&["Tissu 1", "Tissu 2", "Tissu 3", "Tissu 4", "Tissu 5", "Tissu 6", "Tissu 7", "Tissu 8", "Tissu 9"]) },
        Field { key: "tissu_couleur", label: "Couleur du tissu", kind: Kind::Linked { parent: "tissu" } },
        Field { key: "sol", label: "Revêtement du sol", kind: Kind::Single(&["PVC 1", "PVC 2", "Parquet"]) },
        Field { key: "sol_couleur", label: "Couleur du sol", kind: Kind::Linked { parent: "sol" } },
        Field { key: "barres", label: "Barres de maintien", kind: Kind::Single(&["Inox", "Jaune", "Blanc", "Vert", "Bleu", "Rouge", "Lilas", "Gris", "Noir", "Orange"]) },
    ] },
];

/// Valeurs possibles d'un champ « lié » selon la valeur du champ parent.
pub fn linked_values(parent_key: &str, parent_value: &str) -> &'static [&'static str] {
    match (parent_key, parent_value) {
        ("tissu", "Tissu 1") => &["Marron", "Rouge", "Turquoise", "Jaune"],
        ("tissu", "Tissu 2") => &["Bleu", "Taupe", "Vert", "Orange"],
        ("tissu", "Tissu 3") => &["Marron", "Vert", "Rouge", "Bleu"],
        ("tissu", "Tissu 4") => &["Bleu", "Vert", "Rouge", "Noir"],
        ("tissu", "Tissu 5") => &["Gris", "Violet", "Rouge", "Multicolor"],
        ("tissu", "Tissu 6") => &["Mauve", "Vert", "Gris", "Jaune"],
        ("tissu", "Tissu 7") => &["Rouge", "Vert", "Bleu", "Sable"],
        ("tissu", "Tissu 8") => &["Gris", "Bleu", "Jaune", "Vert"],
        ("tissu", "Tissu 9") => &["Orange", "Rouge", "Marron", "Chocolat"],
        ("sol", "PVC 1") => &["Bleu ciel", "Sable", "Gris", "Vert"],
        ("sol", "PVC 2") => &["Gris", "Bleu", "Vert", "Marron"],
        ("sol", "Parquet") => &["Taiga", "Sierra", "Toundra", "Savannah"],
        _ => &[],
    }
}

/// Image du jeu associée à une option (PNG). Les images seront ajoutées ici quand elles seront fournies,
/// par exemple : `("siege", "Type 1") => Some(include_bytes!("../assets/options/siege-1.png"))`.
pub fn image(_field: &str, _value: &str) -> Option<&'static [u8]> { None }

pub type Options = BTreeMap<String, String>;

pub fn encode(o: &Options) -> Option<String> { if o.is_empty() { None } else { serde_json::to_string(o).ok() } }
pub fn decode(s: Option<String>) -> Options { s.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }

pub fn set(o: &mut Options, key: &str, value: Option<String>) {
    match value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()) { Some(v) => { o.insert(key.into(), v); } None => { o.remove(key); } }
}

pub fn multi(o: &Options, key: &str) -> Vec<String> { o.get(key).map(|v| v.split('|').map(str::to_string).filter(|s| !s.is_empty()).collect()).unwrap_or_default() }
pub fn set_multi(o: &mut Options, key: &str, values: Vec<String>) { set(o, key, if values.is_empty() { None } else { Some(values.join("|")) }); }

pub fn count(o: &Options) -> usize { o.keys().map(|k| if matches!(field(k).map(|f| &f.kind), Some(Kind::Multi(_))) { multi(o, k).len() } else { 1 }).sum() }

pub fn field(key: &str) -> Option<&'static Field> { SECTIONS.iter().flat_map(|s| s.fields.iter()).find(|f| f.key == key) }

/// Lignes « Libellé : valeur » dans l'ordre du jeu, pour les exports.
pub fn lines(o: &Options) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for s in SECTIONS { for f in s.fields {
        let Some(v) = o.get(f.key) else { continue };
        let v = if matches!(f.kind, Kind::Multi(_)) { multi(o, f.key).join(", ") } else { v.clone() };
        out.push((format!("{} - {}", s.title, f.label), v));
    } }
    out
}

pub fn summary(o: &Options) -> String { lines(o).iter().map(|(k, v)| format!("{k} : {v}")).collect::<Vec<_>>().join(" ; ") }
