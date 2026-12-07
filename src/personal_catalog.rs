//! Marques et modèles courants pour l'espace Véhicules personnels (voitures, motos, utilitaires).
//! La catégorie d'un véhicule se déduit du modèle choisi.

use crate::models::VehicleCategory;

const C: VehicleCategory = VehicleCategory::Car;
const M: VehicleCategory = VehicleCategory::Motorcycle;
const V: VehicleCategory = VehicleCategory::Van;

pub type Models = &'static [(&'static str, VehicleCategory)];

pub const BRANDS: &[(&str, Models)] = &[
    ("Alfa Romeo", &[("Giulia", C), ("Giulietta", C), ("Stelvio", C), ("Tonale", C), ("MiTo", C)]),
    ("Alpine", &[("A110", C), ("A290", C)]),
    ("Aprilia", &[("RS 125", M), ("RS 660", M), ("Tuono 660", M), ("SR GT 200", M), ("SX 125", M), ("Tuareg 660", M)]),
    ("Audi", &[("A1", C), ("A3", C), ("A4", C), ("A5", C), ("A6", C), ("Q2", C), ("Q3", C), ("Q5", C), ("Q7", C), ("Q8", C), ("e-tron", C), ("TT", C)]),
    ("BMW", &[("Série 1", C), ("Série 2", C), ("Série 3", C), ("Série 4", C), ("Série 5", C), ("X1", C), ("X2", C), ("X3", C), ("X5", C), ("i3", C), ("i4", C), ("iX", C), ("R 1250 GS", M), ("F 850 GS", M), ("S 1000 RR", M), ("G 310 R", M), ("C 400 GT", M)]),
    ("BYD", &[("Atto 3", C), ("Dolphin", C), ("Seal", C), ("Han", C)]),
    ("Citroën", &[("C1", C), ("C3", C), ("C3 Aircross", C), ("C4", C), ("C4 Picasso", C), ("C5 Aircross", C), ("C5 X", C), ("Berlingo", C), ("Berlingo Van", V), ("Jumpy", V), ("Jumper", V), ("Nemo", V), ("Ami", C)]),
    ("Cupra", &[("Born", C), ("Formentor", C), ("Leon", C), ("Ateca", C), ("Tavascan", C)]),
    ("Dacia", &[("Sandero", C), ("Sandero Stepway", C), ("Logan", C), ("Duster", C), ("Jogger", C), ("Spring", C), ("Lodgy", C), ("Dokker", V)]),
    ("DS Automobiles", &[("DS 3", C), ("DS 4", C), ("DS 7", C), ("DS 9", C)]),
    ("Ducati", &[("Monster", M), ("Panigale V2", M), ("Panigale V4", M), ("Multistrada V4", M), ("Scrambler", M), ("Diavel", M), ("Streetfighter V4", M), ("DesertX", M)]),
    ("Fiat", &[("500", C), ("500X", C), ("500L", C), ("Panda", C), ("Tipo", C), ("Punto", C), ("Doblò", V), ("Ducato", V), ("Fiorino", V), ("Scudo", V), ("Talento", V)]),
    ("Ford", &[("Fiesta", C), ("Focus", C), ("Puma", C), ("Kuga", C), ("Mondeo", C), ("Mustang", C), ("Mustang Mach-E", C), ("EcoSport", C), ("Transit", V), ("Transit Custom", V), ("Transit Connect", V), ("Ranger", V)]),
    ("Harley-Davidson", &[("Sportster S", M), ("Street Glide", M), ("Fat Boy", M), ("Iron 883", M), ("Pan America", M), ("Road King", M), ("Nightster", M)]),
    ("Honda", &[("Civic", C), ("Jazz", C), ("HR-V", C), ("CR-V", C), ("e:Ny1", C), ("ZR-V", C), ("CB500F", M), ("CB650R", M), ("CBR650R", M), ("CBR1000RR", M), ("Africa Twin", M), ("Transalp", M), ("X-ADV", M), ("Forza 125", M), ("PCX 125", M), ("SH 125", M), ("NC750X", M), ("Hornet 750", M), ("Rebel 500", M), ("MSX 125", M)]),
    ("Husqvarna", &[("Svartpilen 401", M), ("Vitpilen 401", M), ("Norden 901", M), ("701 Enduro", M)]),
    ("Hyundai", &[("i10", C), ("i20", C), ("i30", C), ("Bayon", C), ("Kona", C), ("Tucson", C), ("Santa Fe", C), ("Ioniq 5", C), ("Ioniq 6", C)]),
    ("Iveco", &[("Daily", V), ("Eurocargo", V)]),
    ("Jaguar", &[("E-Pace", C), ("F-Pace", C), ("F-Type", C), ("XE", C), ("XF", C), ("I-Pace", C)]),
    ("Jeep", &[("Avenger", C), ("Renegade", C), ("Compass", C), ("Wrangler", C), ("Grand Cherokee", C), ("Cherokee", C)]),
    ("Kawasaki", &[("Z650", M), ("Z900", M), ("Z H2", M), ("Ninja 400", M), ("Ninja 650", M), ("Ninja ZX-6R", M), ("Ninja ZX-10R", M), ("Versys 650", M), ("Versys 1000", M), ("Vulcan S", M), ("KLE 500", M)]),
    ("Kia", &[("Picanto", C), ("Rio", C), ("Ceed", C), ("Stonic", C), ("Niro", C), ("Sportage", C), ("Sorento", C), ("EV6", C), ("EV9", C), ("XCeed", C)]),
    ("KTM", &[("Duke 125", M), ("Duke 390", M), ("Duke 790", M), ("Duke 890", M), ("RC 390", M), ("Adventure 390", M), ("Adventure 890", M), ("Adventure 1290", M), ("EXC 300", M), ("Super Duke 1290", M)]),
    ("Kymco", &[("Agility 125", M), ("Like 125", M), ("Downtown 350", M), ("X-Town 300", M), ("People S 125", M), ("AK 550", M)]),
    ("Lancia", &[("Ypsilon", C), ("Delta", C)]),
    ("Land Rover", &[("Defender", C), ("Discovery", C), ("Discovery Sport", C), ("Range Rover", C), ("Range Rover Evoque", C), ("Range Rover Velar", C), ("Range Rover Sport", C)]),
    ("Lexus", &[("CT", C), ("UX", C), ("NX", C), ("RX", C), ("IS", C), ("ES", C)]),
    ("Maserati", &[("Ghibli", C), ("Levante", C), ("Grecale", C), ("MC20", C)]),
    ("Mazda", &[("Mazda2", C), ("Mazda3", C), ("Mazda6", C), ("CX-3", C), ("CX-30", C), ("CX-5", C), ("MX-5", C), ("MX-30", C)]),
    ("Mercedes-Benz", &[("Classe A", C), ("Classe B", C), ("Classe C", C), ("Classe E", C), ("Classe S", C), ("CLA", C), ("GLA", C), ("GLB", C), ("GLC", C), ("GLE", C), ("EQA", C), ("EQB", C), ("EQC", C), ("Vito", V), ("Sprinter", V), ("Citan", V), ("Classe V", V)]),
    ("MG", &[("MG3", C), ("MG4", C), ("MG5", C), ("ZS", C), ("HS", C), ("Marvel R", C)]),
    ("Mini", &[("Cooper", C), ("Cooper S", C), ("Countryman", C), ("Clubman", C), ("Cabrio", C), ("Mini Electric", C)]),
    ("Mitsubishi", &[("Space Star", C), ("ASX", C), ("Eclipse Cross", C), ("Outlander", C), ("L200", V), ("Pajero", C)]),
    ("Moto Guzzi", &[("V7", M), ("V85 TT", M), ("V9", M), ("V100 Mandello", M)]),
    ("MBK", &[("Booster", M), ("Nitro", M), ("Ovetto", M), ("Stunt", M), ("Spirit", M)]),
    ("Nissan", &[("Micra", C), ("Juke", C), ("Qashqai", C), ("X-Trail", C), ("Leaf", C), ("Ariya", C), ("Note", C), ("Pulsar", C), ("Navara", V), ("NV200", V), ("Primastar", V), ("Interstar", V)]),
    ("Opel", &[("Corsa", C), ("Astra", C), ("Mokka", C), ("Crossland", C), ("Grandland", C), ("Insignia", C), ("Combo", V), ("Vivaro", V), ("Movano", V), ("Zafira", C)]),
    ("Peugeot", &[("108", C), ("208", C), ("2008", C), ("308", C), ("3008", C), ("408", C), ("508", C), ("5008", C), ("e-208", C), ("e-2008", C), ("Rifter", C), ("Partner", V), ("Expert", V), ("Boxer", V), ("Django 125", M), ("Kisbee 50", M), ("Speedfight 50", M), ("Tweet 125", M), ("Pulsion 125", M), ("Metropolis", M), ("Citystar 125", M)]),
    ("Piaggio", &[("Liberty 125", M), ("Medley 125", M), ("Beverly 300", M), ("MP3 300", M), ("Zip 50", M), ("Typhoon 125", M), ("Porter", V)]),
    ("Polestar", &[("Polestar 2", C), ("Polestar 3", C), ("Polestar 4", C)]),
    ("Porsche", &[("718 Cayman", C), ("718 Boxster", C), ("911", C), ("Panamera", C), ("Macan", C), ("Cayenne", C), ("Taycan", C)]),
    ("Renault", &[("Twingo", C), ("Clio", C), ("Captur", C), ("Mégane", C), ("Mégane E-Tech", C), ("Scénic", C), ("Arkana", C), ("Austral", C), ("Kadjar", C), ("Koleos", C), ("Zoé", C), ("Talisman", C), ("Espace", C), ("Kangoo", V), ("Trafic", V), ("Master", V), ("Express", V)]),
    ("Royal Enfield", &[("Classic 350", M), ("Meteor 350", M), ("Interceptor 650", M), ("Continental GT 650", M), ("Himalayan", M), ("Hunter 350", M)]),
    ("Seat", &[("Ibiza", C), ("Leon", C), ("Arona", C), ("Ateca", C), ("Tarraco", C), ("Mii", C)]),
    ("Skoda", &[("Fabia", C), ("Scala", C), ("Octavia", C), ("Superb", C), ("Kamiq", C), ("Karoq", C), ("Kodiaq", C), ("Enyaq", C)]),
    ("Smart", &[("Fortwo", C), ("Forfour", C), ("#1", C), ("#3", C)]),
    ("Subaru", &[("Impreza", C), ("XV", C), ("Forester", C), ("Outback", C), ("BRZ", C), ("Solterra", C)]),
    ("Suzuki", &[("Swift", C), ("Ignis", C), ("Vitara", C), ("S-Cross", C), ("Jimny", C), ("Across", C), ("SV650", M), ("V-Strom 650", M), ("V-Strom 1050", M), ("GSX-S750", M), ("GSX-S1000", M), ("Hayabusa", M), ("Burgman 125", M), ("Burgman 400", M), ("Address 110", M)]),
    ("SYM", &[("Symphony 125", M), ("Orbit 125", M), ("Fiddle 125", M), ("Cruisym 300", M), ("Joymax Z", M)]),
    ("Tesla", &[("Model 3", C), ("Model S", C), ("Model X", C), ("Model Y", C)]),
    ("Toyota", &[("Aygo", C), ("Aygo X", C), ("Yaris", C), ("Yaris Cross", C), ("Corolla", C), ("C-HR", C), ("RAV4", C), ("Camry", C), ("Prius", C), ("Land Cruiser", C), ("GR86", C), ("bZ4X", C), ("Proace", V), ("Proace City", V), ("Hilux", V)]),
    ("Triumph", &[("Street Triple", M), ("Speed Triple", M), ("Trident 660", M), ("Tiger 660", M), ("Tiger 900", M), ("Tiger 1200", M), ("Bonneville T120", M), ("Speed Twin", M), ("Scrambler 900", M), ("Rocket 3", M)]),
    ("Vespa", &[("Primavera 50", M), ("Primavera 125", M), ("Sprint 125", M), ("GTS 125", M), ("GTS 300", M), ("LX 50", M)]),
    ("Volkswagen", &[("up!", C), ("Polo", C), ("Golf", C), ("T-Cross", C), ("T-Roc", C), ("Tiguan", C), ("Touareg", C), ("Passat", C), ("Arteon", C), ("ID.3", C), ("ID.4", C), ("ID.5", C), ("ID. Buzz", V), ("Touran", C), ("Caddy", V), ("Transporter", V), ("Crafter", V), ("Amarok", V)]),
    ("Volvo", &[("XC40", C), ("XC60", C), ("XC90", C), ("V40", C), ("V60", C), ("V90", C), ("S60", C), ("S90", C), ("EX30", C), ("EX90", C), ("C40", C)]),
    ("Yamaha", &[("MT-07", M), ("MT-09", M), ("MT-03", M), ("MT-125", M), ("YZF-R125", M), ("YZF-R3", M), ("YZF-R6", M), ("YZF-R1", M), ("Ténéré 700", M), ("Tracer 7", M), ("Tracer 9", M), ("XSR700", M), ("XSR900", M), ("T-Max 560", M), ("X-Max 125", M), ("X-Max 300", M), ("NMAX 125", M), ("Tricity 125", M), ("Niken", M)]),
];

pub fn brand_names() -> Vec<&'static str> { BRANDS.iter().map(|(b, _)| *b).collect() }

pub fn models_of(brand: &str) -> Models {
    BRANDS.iter().find(|(b, _)| b.eq_ignore_ascii_case(brand.trim())).map(|(_, m)| *m).unwrap_or(&[])
}

/// Catégories proposées par une marque (pour le filtre Voitures / Motos / Utilitaires).
pub fn categories_of(brand: &str) -> Vec<VehicleCategory> {
    let mut v: Vec<VehicleCategory> = Vec::new();
    for (_, c) in models_of(brand) { if !v.contains(c) { v.push(*c); } }
    v
}

/// Catégorie déduite du couple marque / modèle (`None` si inconnu).
pub fn category_of(brand: &str, model: &str) -> Option<VehicleCategory> {
    models_of(brand).iter().find(|(m, _)| m.eq_ignore_ascii_case(model.trim())).map(|(_, c)| *c)
}
