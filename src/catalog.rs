//! Marques et modèles proposés à la saisie (bus, autocars, midibus, véhicules de service).
//! Liste indicative : la saisie libre reste toujours possible.

use crate::models::VehicleCategory;

pub(crate) struct Brand {
    pub name: &'static str,
    pub urban: &'static [&'static str],
    pub coach: &'static [&'static str],
    pub midi: &'static [&'static str],
}

pub(crate) static BUSES: &[Brand] = &[
    Brand { name: "Alexander Dennis", urban: &["Enviro100EV","Enviro200","Enviro200 MMC","Enviro300","Enviro400","Enviro400 City","Enviro400 MMC","Enviro500"], coach: &["Enviro300 Intercity"], midi: &["Enviro100","Enviro200 Midi"] },
    Brand { name: "BMC", urban: &["Procity","Neocity"], coach: &["Probus","Tourliner"], midi: &["Belde"] },
    Brand { name: "Bluebus", urban: &["12 m"], coach: &[], midi: &["5SE","6SE"] },
    Brand { name: "BYD", urban: &["K7","K8","K9"], coach: &[], midi: &[] },
    Brand { name: "Bova", urban: &[], coach: &["Futura","Lexio","Magiq","Synergy"], midi: &[] },
    Brand { name: "CaetanoBus", urban: &["City Gold","e.City Gold","H2.City Gold"], coach: &["Compass","Levante","Optimo"], midi: &[] },
    Brand { name: "Ebusco", urban: &["2.2","3.0"], coach: &[], midi: &[] },
    Brand { name: "Hess", urban: &["lighTram","lighTram 19 DC","lighTram 25","swissTrolley plus"], coach: &[], midi: &[] },
    Brand { name: "Heuliez Bus", urban: &["GX 127","GX 137","GX 187","GX 217","GX 317","GX 327","GX 337","GX 337 Hybride","GX 337 Electrique","GX 427","GX 437","GX 437 Electrique"], coach: &[], midi: &["GX 117","Access'Bus"] },
    Brand { name: "Hyundai", urban: &["Elec City"], coach: &["Universe"], midi: &["County","Elec City Town"] },
    Brand { name: "Irisbus", urban: &["Agora","Citelis","Citelis 12","Citelis 18","Cityclass","Crealis"], coach: &["Ares","Arway","Axer","Crossway","Evadys","Iliade","Magelys","Proway","Récréo"], midi: &["Domino","Midys"] },
    Brand { name: "Irizar", urban: &["ie bus","ie tram"], coach: &["Century","i3","i4","i5","i6","i6S","i8","PB"], midi: &[] },
    Brand { name: "Iveco Bus", urban: &["Crealis","Citelis","E-Way","E-Way 12","E-Way 18","Urbanway","Urbanway 10.5","Urbanway 12","Urbanway 18"], coach: &["Arway","Crossway","Crossway LE","Crossway Line","Crossway Pop","Evadys","Magelys","Récréo"], midi: &["Daily Line","Daily Minibus","Daily Tourys","Streetway"] },
    Brand { name: "Karsan", urban: &["e-ATA 10","e-ATA 12","e-ATA 18"], coach: &[], midi: &["ATAK","e-ATAK","e-JEST","JEST","Star"] },
    Brand { name: "MAN", urban: &["Lion's City","Lion's City E","Lion's City G","Lion's City GL","Lion's City Hybrid","Lion's City L","Lion's City Suburban"], coach: &["Lion's Coach","Lion's Coach C","Lion's Coach L","Lion's Intercity","Lion's Intercity LE","Lion's Regio","Lion's Regio C","Lion's Regio L"], midi: &[] },
    Brand { name: "Mercedes-Benz", urban: &["Capacity","Capacity L","Citaro","Citaro G","Citaro Hybrid","Citaro K","Citaro NGT","Conecto","Conecto G","eCitaro","eCitaro G"], coach: &["Integro","Intouro","Tourismo","Tourino","Travego"], midi: &["Sprinter City 35","Sprinter City 45","Sprinter City 65","Sprinter Transfer 45","Sprinter Travel 45","Sprinter Travel 65"] },
    Brand { name: "Neoplan", urban: &["Centroliner","Metroliner"], coach: &["Cityliner","Jetliner","Skyliner","Starliner","Tourliner","Transliner","Trendliner"], midi: &[] },
    Brand { name: "Optare", urban: &["MetroCity","MetroCity EV","Metrodecker","Tempo"], coach: &[], midi: &["Solo","Versa"] },
    Brand { name: "Otokar", urban: &["Kent C","Kent LF"], coach: &["Doruk","Navigo","Territo","Vectio"], midi: &["Centro","Sultan"] },
    Brand { name: "Renault", urban: &["Agora L","Agora S","PR100","PR180","R312","SC10","SC270"], coach: &["FR1","Ares","Iliade","Tracer"], midi: &["Master"] },
    Brand { name: "Scania", urban: &["Citywide LE","Citywide LE Suburban","Citywide LF","Citywide LF Articulated","Citywide LF Hybrid","OmniCity","OmniLink"], coach: &["Interlink HD","Interlink LD","Interlink MD","OmniExpress","Touring"], midi: &[] },
    Brand { name: "Setra", urban: &["S 415 LE business","S 415 NF"], coach: &["S 415 GT","S 415 GT-HD","S 415 H","S 415 UL","S 416 GT-HD","S 416 H","S 417 GT-HD","S 417 HDH","S 431 DT","S 511 HD","S 515 HD","S 516 HD","S 516 HDH","S 517 HD","S 517 HDH","S 519 HD","S 531 DT"], midi: &["S 415 UL"] },
    Brand { name: "Solaris", urban: &["Trollino 12","Trollino 18","Urbino 10.5","Urbino 12","Urbino 12 Electric","Urbino 12 Hybrid","Urbino 12 Hydrogen","Urbino 12 LE","Urbino 15 LE","Urbino 18","Urbino 18 Electric","Urbino 18 Hybrid"], coach: &["InterUrbino 12","InterUrbino 12 LE","Vacanza"], midi: &["Alpino","Urbino 8.9 LE","Urbino 9 LE","Urbino 10.5"] },
    Brand { name: "Sunsundegui", urban: &[], coach: &["Astral","SC5","SC7","Sideral"], midi: &[] },
    Brand { name: "Temsa", urban: &["Avenue","Avenue EV","Avenue Electron"], coach: &["HD","LD","Maraton","Safari"], midi: &["MD9","MD9 electriCITY","Prestij","TS 30","TS 35"] },
    Brand { name: "VDL", urban: &["Citea LLE-99","Citea LLE-115","Citea LLE-120","Citea SLE-120","Citea SLF-120","Citea SLF-120 Electric","Citea SLFA-180","Citea SLFA-181 Electric","Citea XLE-145 Electric"], coach: &["Futura FDD2","Futura FHD2","Futura FMD2"], midi: &[] },
    Brand { name: "Van Hool", urban: &["A 300 Hybrid","A 308","A 309","A 330","A 330 Fuel Cell","A 360","AG 300","AG 500","EX 15 H","EX 16 H","EX 17 H"], coach: &["CX 35","CX 45","TDX 25 Astromega","TX 16 Alicron","TX 17 Alicron","TX 18 Alicron","TX 19 Alicron","TX 21 Astromega","TX 27 Astromega"], midi: &[] },
    Brand { name: "Volvo", urban: &["7700","7700 Hybrid","7900","7900 Electric","7900 Electric Articulated","7900 Hybrid","8900 LE"], coach: &["8700","8900","9500","9700","9900"], midi: &[] },
    Brand { name: "Wrightbus", urban: &["Eclipse","Gemini","Kite Hydroliner","SRM","StreetAir","StreetCar","StreetDeck","StreetDeck Hydroliner","StreetLite"], coach: &[], midi: &["StreetLite Micro"] },
    Brand { name: "Yutong", urban: &["E8","E10","E12","ICe12","U12"], coach: &["GT12","T13","TC12","TCe12","ZK6122H9","ZK6128H"], midi: &[] },
];

pub(crate) static SERVICE: &[(&str, &[&str])] = &[
    ("Citroën", &["Berlingo","C3","C4","Jumper","Jumpy","ë-Berlingo","ë-Jumpy"]),
    ("Dacia", &["Duster","Jogger","Sandero","Spring"]),
    ("Fiat", &["500","Doblo","Ducato","Panda","Scudo"]),
    ("Ford", &["Focus","Kuga","Transit","Transit Connect","Transit Custom","E-Transit"]),
    ("Mercedes-Benz", &["Citan","Classe A","eVito","Sprinter","Vito"]),
    ("Nissan", &["Leaf","Primastar","Townstar"]),
    ("Opel", &["Combo","Movano","Vivaro"]),
    ("Peugeot", &["2008","208","308","Boxer","e-Expert","e-Partner","Expert","Partner","Rifter"]),
    ("Renault", &["Captur","Clio","Kangoo","Kangoo E-Tech","Master","Master E-Tech","Mégane","Trafic","Zoé"]),
    ("Tesla", &["Model 3","Model Y"]),
    ("Toyota", &["Corolla","Hilux","Proace","Yaris"]),
    ("Volkswagen", &["Caddy","Crafter","Golf","Passat","Transporter"]),
];

fn for_category(b: &Brand, c: VehicleCategory) -> Vec<&'static str> {
    match c {
        VehicleCategory::UrbanBus | VehicleCategory::ArticulatedBus => b.urban.to_vec(),
        VehicleCategory::Coach => b.coach.to_vec(),
        VehicleCategory::Midibus => b.midi.to_vec(),
        _ => b.urban.iter().chain(b.coach).chain(b.midi).copied().collect(),
    }
}

fn sorted_unique(mut v: Vec<String>) -> Vec<String> {
    v.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    v.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    v
}

pub fn brands(c: VehicleCategory) -> Vec<String> {
    if c == VehicleCategory::ServiceVehicle { return sorted_unique(SERVICE.iter().map(|(k, _)| k.to_string()).collect()); }
    let mut out: Vec<String> = BUSES.iter().filter(|b| !for_category(b, c).is_empty()).map(|b| b.name.to_string()).collect();
    if c == VehicleCategory::Other { out.extend(SERVICE.iter().map(|(k, _)| k.to_string())); }
    sorted_unique(out)
}

pub fn models(c: VehicleCategory, brand: Option<&str>) -> Vec<String> {
    let brand = brand.map(str::trim).filter(|b| !b.is_empty());
    let matches = |name: &str| brand.map_or(true, |b| name.eq_ignore_ascii_case(b));
    let mut all: Vec<String> = Vec::new();
    if c != VehicleCategory::ServiceVehicle {
        for b in BUSES.iter().filter(|b| matches(b.name)) { all.extend(for_category(b, c).into_iter().map(String::from)); }
    }
    if matches!(c, VehicleCategory::ServiceVehicle | VehicleCategory::Other) {
        for (k, v) in SERVICE.iter().filter(|(k, _)| matches(k)) { let _ = k; all.extend(v.iter().map(|x| x.to_string())); }
    }
    // marque connue mais sans modèle dans cette catégorie : on propose tous ses modèles
    if all.is_empty() && brand.is_some() {
        for b in BUSES.iter().filter(|b| matches(b.name)) { all.extend(b.urban.iter().chain(b.coach).chain(b.midi).map(|x| x.to_string())); }
    }
    sorted_unique(all)
}

/// Marques de bus / autocars / midibus (assistant d'ajout Transport Manager).
pub fn bus_brands() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = BUSES.iter().map(|b| b.name).collect();
    v.sort_by_key(|n| n.to_lowercase());
    v
}

/// Modèles d'une marque de bus, avec la catégorie qui en découle.
pub fn bus_models(brand: &str) -> Vec<(&'static str, VehicleCategory)> {
    let Some(b) = BUSES.iter().find(|b| b.name.eq_ignore_ascii_case(brand.trim())) else { return Vec::new() };
    let mut v: Vec<(&'static str, VehicleCategory)> = Vec::new();
    for (list, cat) in [(b.urban, VehicleCategory::UrbanBus), (b.coach, VehicleCategory::Coach), (b.midi, VehicleCategory::Midibus)] {
        for m in list { if !v.iter().any(|(x, _)| x.eq_ignore_ascii_case(m)) { v.push((m, cat)); } }
    }
    v
}
