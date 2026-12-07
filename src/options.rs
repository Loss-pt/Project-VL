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

const GIRO_TYPES: &[&str] = &["Diodes", "Diodes blanches", "Diodes couleurs", "Diodes couleurs blanches", "Pastilles"];
const OUI_NON: &[&str] = &["Oui", "Non"];

pub const SECTIONS: &[Section] = &[
    Section { title: "Option d'usine", fields: &[
        Field { key: "agenouillement", label: "Agenouillement", kind: Kind::Single(OUI_NON) },
        Field { key: "ufr", label: "Emplacement UFR", kind: Kind::Single(OUI_NON) },
        Field { key: "plateforme", label: "Plateforme rétractable", kind: Kind::Single(&["Non", "Manuelle", "Électrique"]) },
        Field { key: "clim", label: "Climatisation", kind: Kind::Single(&["Non", "Climatisation", "Climatisation chauffeur", "Ventilation renforcée"]) },
        Field { key: "portes_type", label: "Portes", kind: Kind::Single(&["2 portes électriques", "2 portes pneumatiques", "3 portes électriques", "3 portes pneumatiques", "4 portes électriques", "4 portes pneumatiques"]) },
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
        Field { key: "giro_avant_type", label: "Avant : affichage", kind: Kind::Single(GIRO_TYPES) },
        Field { key: "giro_avant", label: "Avant : texte", kind: Kind::Text("ex. 3 CAMPUS M. GAUTIER") },
        Field { key: "giro_lateral_type", label: "Latéral : affichage", kind: Kind::Single(GIRO_TYPES) },
        Field { key: "giro_lateral", label: "Latéral : texte", kind: Kind::Text("ex. 3 CAMPUS M. GAUTIER") },
        Field { key: "giro_arriere_type", label: "Arrière : affichage", kind: Kind::Single(GIRO_TYPES) },
        Field { key: "giro_arriere", label: "Arrière : texte", kind: Kind::Text("Pas de girouette") },
    ] },
    Section { title: "Billettiques", fields: &[
        Field { key: "billettique", label: "Équipements", kind: Kind::Multi(&["Oblitérateur", "Valideur magnétique", "Valideur à puce", "Valideurs hybride"]) },
    ] },
    Section { title: "Personnalisation", fields: &[
        Field { key: "siege", label: "Siège", kind: Kind::Single(&["Type 1", "Type 2", "Type 3", "Type 4"]) },
        Field { key: "tissu", label: "Revêtement de siège", kind: Kind::Single(&["Tissu 1", "Tissu 2", "Tissu 3", "Tissu 4", "Tissu 5", "Tissu 6", "Tissu 7", "Tissu 8", "Cuir"]) },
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
        ("tissu", "Cuir") => &["Orange", "Rouge", "Marron", "Chocolat"],
        ("sol", "PVC 1") => &["Bleu ciel", "Sable", "Gris", "Vert"],
        ("sol", "PVC 2") => &["Gris", "Bleu", "Vert", "Marron"],
        ("sol", "Parquet") => &["Taiga", "Sierra", "Toundra", "Savannah"],
        _ => &[],
    }
}

macro_rules! img { ($n:literal) => { Some(include_bytes!(concat!("../assets/options/", $n, ".png")).as_slice()) }; }

/// Image du jeu (PNG réduit, intégré à l'exécutable) associée à une valeur d'option.
pub fn image(field: &str, value: &str) -> Option<&'static [u8]> {
    if let Some(giro) = field.strip_prefix("giro_").filter(|g| g.ends_with("_type")) { let _ = giro; return match value {
        "Diodes" => img!("giro-diodes"), "Diodes blanches" => img!("giro-diodes-blanches"), "Diodes couleurs" => img!("giro-diodes-couleurs"),
        "Diodes couleurs blanches" => img!("giro-diodes-couleurs-blanches"), "Pastilles" => img!("giro-pastille"), _ => None }; }
    match (field, value) {
        ("agenouillement", "Oui") => img!("agenouillement"),
        ("ufr", "Oui") => img!("ufr"),
        ("plateforme", "Manuelle" | "Électrique") => img!("plateforme"),
        ("clim", "Climatisation") => img!("clim"),
        ("clim", "Climatisation chauffeur") => img!("clim-chauffeur"),
        ("clim", "Ventilation renforcée") => img!("clim-ventilation"),
        ("atelier", "Balise priorité de feu") => img!("atelier-balise"),
        ("atelier", "Boutons self-service") => img!("atelier-selfservice"),
        ("atelier", "Boutons arrêts demandés supplémentaires") => img!("atelier-stop"),
        ("atelier", "Caméra de vidéo-protection") => img!("atelier-camera"),
        ("atelier", "Panneau de pub arrière") => img!("atelier-pubar"),
        ("atelier", "Panneau de pub avant") => img!("atelier-pubav"),
        ("atelier", "Panneau de pub latéral") => img!("atelier-publat"),
        ("atelier", "Éthylotest anti-démarrage") => img!("atelier-ethylo"),
        ("atelier", "Radio FM") => img!("atelier-radio"),
        ("atelier", "Wifi") => img!("atelier-wifi"),
        ("atelier", "Ports USB") => img!("atelier-usb"),
        ("saeiv", "Bandeau lumineux") => img!("saeiv-bandeau"),
        ("saeiv", "Écran TFT") => img!("saeiv-ecran"),
        ("saeiv", "Haut-parleurs") => img!("saeiv-hp"),
        ("saeiv", "Pupitre conducteur") => img!("saeiv-pupitre"),
        ("saeiv", "Téléphone radio") => img!("saeiv-phonie"),
        ("billettique", "Oblitérateur") => img!("billet-obliterateur"),
        ("billettique", "Valideur magnétique") => img!("billet-valideurmagnetique"),
        ("billettique", "Valideur à puce") => img!("billet-valideurpuce"),
        ("siege", "Type 1") => img!("siege-1"), ("siege", "Type 2") => img!("siege-2"), ("siege", "Type 3") => img!("siege-3"), ("siege", "Type 4") => img!("siege-4"),
        ("tissu", "Tissu 1") => img!("tissu-1"), ("tissu", "Tissu 2") => img!("tissu-2"), ("tissu", "Tissu 3") => img!("tissu-3"),
        ("tissu", "Tissu 4") => img!("tissu-4"), ("tissu", "Tissu 5") => img!("tissu-5"), ("tissu", "Tissu 6") => img!("tissu-6"),
        ("tissu", "Tissu 7") => img!("tissu-7"), ("tissu", "Tissu 8") => img!("tissu-8"), ("tissu", "Cuir") => img!("tissu-9"),
        ("sol", "PVC 1") => img!("sol-pvc1"), ("sol", "PVC 2") => img!("sol-pvc2"), ("sol", "Parquet") => img!("sol-parquet"),
        ("barres", "Inox") => img!("barres-1"), ("barres", "Jaune") => img!("barres-2"), ("barres", "Blanc") => img!("barres-3"),
        ("barres", "Vert") => img!("barres-4"), ("barres", "Bleu") => img!("barres-5"), ("barres", "Rouge") => img!("barres-6"),
        ("barres", "Lilas") => img!("barres-7"), ("barres", "Gris") => img!("barres-8"), ("barres", "Noir") => img!("barres-9"), ("barres", "Orange") => img!("barres-10"),
        _ => None,
    }
}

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
