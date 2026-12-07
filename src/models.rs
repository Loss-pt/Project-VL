//! Modèles de données. Les valeurs numériques des énumérations et les noms de tables/colonnes
//! sont identiques à ceux de la version C# (0.1.x / 0.2.x) : les bases existantes restent lisibles.

use chrono::NaiveDate;

macro_rules! int_enum {
    ($name:ident { $($var:ident = $n:expr => $fr:expr),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name { $($var = $n),+ }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$var),+];
            pub fn from_i64(v: i64) -> Option<$name> { match v { $($n => Some($name::$var),)+ _ => None } }
            pub fn label(self) -> &'static str { match self { $($name::$var => $fr),+ } }
            pub fn as_i64(self) -> i64 { self as i64 }
        }
    };
}

int_enum!(Space { Game = 0 => "Transport Manager", Personal = 1 => "Véhicules personnels", Fleet = 2 => "Transport de voyageurs" });
int_enum!(VehicleStatus { InService = 0 => "En service", Immobilised = 1 => "Immobilisé", ForSale = 2 => "En vente", Retired = 3 => "Réformé" });
int_enum!(VehicleCategory {
    Car = 0 => "Voiture", Motorcycle = 1 => "Moto", Van = 2 => "Utilitaire", UrbanBus = 3 => "Bus urbain",
    ArticulatedBus = 4 => "Bus articulé", Midibus = 5 => "Midibus", Coach = 6 => "Autocar",
    ServiceVehicle = 7 => "Véhicule de service", Other = 8 => "Autre"
});
int_enum!(EnergyType { Diesel = 0 => "Diesel", Petrol = 1 => "Essence", Cng = 2 => "GNV", Hybrid = 3 => "Hybride", Electric = 4 => "Électrique", Hydrogen = 5 => "Hydrogène" });
int_enum!(DocumentType {
    RegistrationCard = 0 => "Carte grise", Insurance = 1 => "Assurance", TechnicalInspection = 2 => "Contrôle technique",
    Tachograph = 3 => "Tachygraphe", RegulatoryCheck = 4 => "Visite réglementaire", Extinguisher = 5 => "Extincteurs", Other = 6 => "Autre"
});
int_enum!(InterventionType { Preventive = 0 => "Préventif", Corrective = 1 => "Correctif", Accident = 2 => "Accident", Inspection = 3 => "Contrôle" });
int_enum!(BreakdownStatus { Open = 0 => "Ouverte", InProgress = 1 => "En cours", Resolved = 2 => "Résolue" });

impl Space {
    pub fn file_name(self) -> &'static str {
        match self { Space::Game => "jeu.db", Space::Personal => "personnel.db", Space::Fleet => "transport.db" }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Owner {
    pub id: i64,
    pub name: String,
    pub contact: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Vehicle {
    pub id: i64,
    pub name: String,
    pub fleet_number: Option<String>,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub plate: Option<String>,
    pub vin: Option<String>,
    pub year: Option<i64>,
    pub mileage: i64,
    pub category: VehicleCategory,
    pub energy: EnergyType,
    pub status: VehicleStatus,
    pub seats_sitting: Option<i64>,
    pub seats_standing: Option<i64>,
    pub euro_norm: Option<String>,
    pub doors: Option<i64>,
    pub ct_due: Option<NaiveDate>,
    pub options: crate::options::Options,
    pub notes: Option<String>,
    // Transport Manager (jeu)
    pub purchase_price: Option<f64>,
    pub purchase_date: Option<NaiveDate>,
    pub wear: Option<i64>,
    pub comfort: Option<i64>,
    // Véhicules personnels
    pub owner_id: Option<i64>,
}

impl Default for Vehicle {
    fn default() -> Self {
        Vehicle {
            id: 0, name: String::new(), fleet_number: None, brand: None, model: None, plate: None, vin: None, year: None,
            mileage: 0, category: VehicleCategory::Car, energy: EnergyType::Diesel, status: VehicleStatus::InService,
            seats_sitting: None, seats_standing: None, euro_norm: None, doors: None, ct_due: None, options: Default::default(), notes: None,
            purchase_price: None, purchase_date: None, wear: None, comfort: None, owner_id: None,
        }
    }
}

fn blank(s: &Option<String>) -> bool { s.as_deref().map_or(true, |x| x.trim().is_empty()) }

impl Vehicle {
    /// Libellé lisible : n° de parc, nom (ou marque + modèle), immatriculation.
    pub fn display(&self) -> String {
        let mut label = if !self.name.trim().is_empty() {
            self.name.trim().to_string()
        } else {
            [self.brand.as_deref(), self.model.as_deref()].iter().flatten().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
        };
        let plate = self.plate.as_deref().map(str::trim).unwrap_or("");
        if label.is_empty() {
            label = if !plate.is_empty() { plate.to_string() } else { format!("Véhicule {}", self.id) };
        } else if !plate.is_empty() && !label.eq_ignore_ascii_case(plate) {
            label = format!("{label} ({plate})");
        }
        if blank(&self.fleet_number) { label } else { format!("{} - {}", self.fleet_number.as_deref().unwrap().trim(), label) }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VehicleDocument {
    pub id: i64,
    pub vehicle_id: i64,
    pub doc_type: DocumentType,
    pub label: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub file_path: Option<String>,
}
impl Default for VehicleDocument {
    fn default() -> Self { Self { id: 0, vehicle_id: 0, doc_type: DocumentType::Other, label: None, due_date: None, file_path: None } }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Intervention {
    pub id: i64,
    pub vehicle_id: i64,
    pub date: NaiveDate,
    pub kind: InterventionType,
    pub description: String,
    pub workshop: Option<String>,
    pub cost: f64,
    pub mileage: Option<i64>,
    pub downtime_days: i64,
}
impl Default for Intervention {
    fn default() -> Self {
        Self { id: 0, vehicle_id: 0, date: today(), kind: InterventionType::Preventive, description: String::new(), workshop: None, cost: 0.0, mileage: None, downtime_days: 0 }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaintenancePlan {
    pub id: i64,
    pub vehicle_id: i64,
    pub task: String,
    pub every_km: Option<i64>,
    pub every_days: Option<i64>,
    pub last_done_date: Option<NaiveDate>,
    pub last_done_km: Option<i64>,
    /// Coût de la dernière réalisation et atelier (espace Véhicules personnels : le plan d'entretien remplace les interventions).
    pub cost: Option<f64>,
    pub workshop: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FuelEntry {
    pub id: i64,
    pub vehicle_id: i64,
    pub date: NaiveDate,
    pub quantity: f64,
    pub amount: f64,
    pub mileage: i64,
    pub full_tank: bool,
}
impl Default for FuelEntry {
    fn default() -> Self { Self { id: 0, vehicle_id: 0, date: today(), quantity: 0.0, amount: 0.0, mileage: 0, full_tank: true } }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Breakdown {
    pub id: i64,
    pub vehicle_id: i64,
    pub date: NaiveDate,
    pub description: String,
    pub status: BreakdownStatus,
    pub resolved_date: Option<NaiveDate>,
}
impl Default for Breakdown {
    fn default() -> Self { Self { id: 0, vehicle_id: 0, date: today(), description: String::new(), status: BreakdownStatus::Open, resolved_date: None } }
}

pub fn today() -> NaiveDate { chrono::Local::now().date_naive() }

/// Contenu complet d'un espace, tel qu'il est édité à l'écran.
#[derive(Debug, Clone, Default)]
pub struct SpaceData {
    pub owners: Vec<Owner>,
    pub vehicles: Vec<Vehicle>,
    pub documents: Vec<VehicleDocument>,
    pub plans: Vec<MaintenancePlan>,
    pub interventions: Vec<Intervention>,
    pub fuel: Vec<FuelEntry>,
    pub breakdowns: Vec<Breakdown>,
}

impl SpaceData {
    pub fn vehicle(&self, id: i64) -> Option<&Vehicle> { self.vehicles.iter().find(|v| v.id == id) }
}

impl SpaceData {
    /// Espace Véhicules personnels : les interventions sont regroupées dans le plan d'entretien (une ligne « réalisée » par intervention).
    /// Renvoie le nombre d'interventions déplacées.
    pub fn merge_interventions_into_plans(&mut self) -> usize {
        let list = std::mem::take(&mut self.interventions);
        let n = list.len();
        for i in list {
            let task = if i.description.trim().is_empty() { i.kind.label().to_string() } else { i.description.trim().to_string() };
            self.plans.push(MaintenancePlan {
                id: 0, vehicle_id: i.vehicle_id, task, every_km: None, every_days: None, last_done_date: Some(i.date), last_done_km: i.mileage,
                cost: if i.cost > 0.0 { Some(i.cost) } else { None }, workshop: i.workshop,
            });
        }
        n
    }
}
