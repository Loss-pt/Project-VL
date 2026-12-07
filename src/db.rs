//! Stockage SQLite : un fichier par espace, schéma compatible avec la version C#.

use crate::models::*;
use chrono::NaiveDate;
use rusqlite::{params, Connection, Row};
use std::path::{Path, PathBuf};

pub type DbResult<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String { e.to_string() }

pub struct SpaceStore {
    pub folder: PathBuf,
}

impl SpaceStore {
    pub fn new(folder: impl Into<PathBuf>) -> std::io::Result<Self> {
        let folder = folder.into();
        std::fs::create_dir_all(&folder)?;
        Ok(Self { folder })
    }

    /// %APPDATA%\Parcora (ou équivalent sur les autres systèmes).
    pub fn default_folder() -> PathBuf {
        let base = std::env::var_os("APPDATA").map(PathBuf::from)
            .or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from))
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("Parcora")
    }

    pub fn db_path(&self, space: Space) -> PathBuf { self.folder.join(space.file_name()) }

    pub fn open(&self, space: Space) -> DbResult<Connection> { open_db(&self.db_path(space)) }

    pub fn load(&self, space: Space) -> DbResult<SpaceData> { load_all(&self.open(space)?) }
}

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS Owners (
    Id INTEGER NOT NULL CONSTRAINT PK_Owners PRIMARY KEY AUTOINCREMENT,
    Name TEXT NOT NULL,
    Contact TEXT NULL
);
CREATE TABLE IF NOT EXISTS Vehicles (
    Id INTEGER NOT NULL CONSTRAINT PK_Vehicles PRIMARY KEY AUTOINCREMENT,
    Name TEXT NOT NULL,
    FleetNumber TEXT NULL, Brand TEXT NULL, Model TEXT NULL, Plate TEXT NULL, Vin TEXT NULL,
    Year INTEGER NULL,
    Mileage INTEGER NOT NULL,
    Category INTEGER NOT NULL,
    Energy INTEGER NOT NULL,
    Status INTEGER NOT NULL,
    SeatsSitting INTEGER NULL, SeatsStanding INTEGER NULL,
    EuroNorm TEXT NULL, Notes TEXT NULL,
    PurchasePrice REAL NULL, PurchaseDate TEXT NULL,
    Wear INTEGER NULL, Comfort INTEGER NULL,
    OwnerId INTEGER NULL,
    Doors INTEGER NULL,
    CtDue TEXT NULL,
    Options TEXT NULL,
    CONSTRAINT FK_Vehicles_Owners_OwnerId FOREIGN KEY (OwnerId) REFERENCES Owners (Id) ON DELETE SET NULL
);
CREATE TABLE IF NOT EXISTS Documents (
    Id INTEGER NOT NULL CONSTRAINT PK_Documents PRIMARY KEY AUTOINCREMENT,
    VehicleId INTEGER NOT NULL, Type INTEGER NOT NULL, Label TEXT NULL, DueDate TEXT NULL, FilePath TEXT NULL,
    CONSTRAINT FK_Documents_Vehicles_VehicleId FOREIGN KEY (VehicleId) REFERENCES Vehicles (Id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS Interventions (
    Id INTEGER NOT NULL CONSTRAINT PK_Interventions PRIMARY KEY AUTOINCREMENT,
    VehicleId INTEGER NOT NULL, Date TEXT NOT NULL, Type INTEGER NOT NULL, Description TEXT NOT NULL,
    Workshop TEXT NULL, Cost REAL NOT NULL, Mileage INTEGER NULL, DowntimeDays INTEGER NOT NULL,
    CONSTRAINT FK_Interventions_Vehicles_VehicleId FOREIGN KEY (VehicleId) REFERENCES Vehicles (Id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS Plans (
    Id INTEGER NOT NULL CONSTRAINT PK_Plans PRIMARY KEY AUTOINCREMENT,
    VehicleId INTEGER NOT NULL, Task TEXT NOT NULL, EveryKm INTEGER NULL, EveryDays INTEGER NULL,
    LastDoneDate TEXT NULL, LastDoneKm INTEGER NULL, Cost REAL NULL, Workshop TEXT NULL,
    CONSTRAINT FK_Plans_Vehicles_VehicleId FOREIGN KEY (VehicleId) REFERENCES Vehicles (Id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS FuelEntries (
    Id INTEGER NOT NULL CONSTRAINT PK_FuelEntries PRIMARY KEY AUTOINCREMENT,
    VehicleId INTEGER NOT NULL, Date TEXT NOT NULL, Quantity REAL NOT NULL, Amount REAL NOT NULL, Mileage INTEGER NOT NULL, FullTank INTEGER NOT NULL,
    CONSTRAINT FK_FuelEntries_Vehicles_VehicleId FOREIGN KEY (VehicleId) REFERENCES Vehicles (Id) ON DELETE CASCADE
);
CREATE TABLE IF NOT EXISTS Breakdowns (
    Id INTEGER NOT NULL CONSTRAINT PK_Breakdowns PRIMARY KEY AUTOINCREMENT,
    VehicleId INTEGER NOT NULL, Date TEXT NOT NULL, Description TEXT NOT NULL, Status INTEGER NOT NULL, ResolvedDate TEXT NULL,
    CONSTRAINT FK_Breakdowns_Vehicles_VehicleId FOREIGN KEY (VehicleId) REFERENCES Vehicles (Id) ON DELETE CASCADE
);
"#;

pub fn open_db(path: &Path) -> DbResult<Connection> {
    let conn = Connection::open(path).map_err(err)?;
    conn.busy_timeout(std::time::Duration::from_secs(5)).map_err(err)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;").map_err(err)?;
    conn.execute_batch(SCHEMA).map_err(err)?;
    // migration : colonne « Portes » ajoutée en 0.5.0
    let has_doors = conn.prepare("PRAGMA table_info(Vehicles)").map_err(err)?
        .query_map([], |r| r.get::<_, String>(1)).map_err(err)?.filter_map(|x| x.ok()).any(|n| n == "Doors");
    if !has_doors { conn.execute_batch("ALTER TABLE Vehicles ADD COLUMN Doors INTEGER NULL;").map_err(err)?; }
    // migration : date limite du contrôle technique (0.8.0)
    let has_ct = conn.prepare("PRAGMA table_info(Vehicles)").map_err(err)?
        .query_map([], |r| r.get::<_, String>(1)).map_err(err)?.filter_map(|x| x.ok()).any(|n| n == "CtDue");
    if !has_ct { conn.execute_batch("ALTER TABLE Vehicles ADD COLUMN CtDue TEXT NULL;").map_err(err)?; }
    // migration : coût et atelier des plans d'entretien (0.10.0)
    for (col, ddl) in [("Cost", "REAL"), ("Workshop", "TEXT")] {
        let has = conn.prepare("PRAGMA table_info(Plans)").map_err(err)?
            .query_map([], |r| r.get::<_, String>(1)).map_err(err)?.filter_map(|x| x.ok()).any(|n| n == col);
        if !has { conn.execute_batch(&format!("ALTER TABLE Plans ADD COLUMN {col} {ddl} NULL;")).map_err(err)?; }
    }
    // migration : options du véhicule (JSON)
    let has_opt = conn.prepare("PRAGMA table_info(Vehicles)").map_err(err)?
        .query_map([], |r| r.get::<_, String>(1)).map_err(err)?.filter_map(|x| x.ok()).any(|n| n == "Options");
    if !has_opt { conn.execute_batch("ALTER TABLE Vehicles ADD COLUMN Options TEXT NULL;").map_err(err)?; }
    Ok(conn)
}

// ---------- conversions ----------
fn date_to_sql(d: NaiveDate) -> String { format!("{} 00:00:00", d.format("%Y-%m-%d")) }
fn date_from_sql(s: &str) -> Option<NaiveDate> { s.get(0..10).and_then(|x| NaiveDate::parse_from_str(x, "%Y-%m-%d").ok()) }
fn norm(s: &Option<String>) -> Option<String> { s.as_ref().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()) }

fn g_date(r: &Row, i: usize) -> rusqlite::Result<Option<NaiveDate>> { Ok(r.get::<_, Option<String>>(i)?.and_then(|s| date_from_sql(&s))) }
fn g_date_req(r: &Row, i: usize) -> rusqlite::Result<NaiveDate> { Ok(g_date(r, i)?.unwrap_or_else(today)) }

// ---------- chargement ----------
pub fn load_all(c: &Connection) -> DbResult<SpaceData> {
    let mut d = SpaceData::default();
    d.owners = query(c, "SELECT Id, Name, Contact FROM Owners ORDER BY Id", |r| Ok(Owner { id: r.get(0)?, name: r.get(1)?, contact: r.get(2)? }))?;
    d.vehicles = query(c,
        "SELECT Id, Name, FleetNumber, Brand, Model, Plate, Vin, Year, Mileage, Category, Energy, Status, SeatsSitting, SeatsStanding, EuroNorm, Notes, PurchasePrice, PurchaseDate, Wear, Comfort, OwnerId, Doors, CtDue, Options FROM Vehicles ORDER BY Id",
        |r| Ok(Vehicle {
            id: r.get(0)?, name: r.get(1)?, fleet_number: r.get(2)?, brand: r.get(3)?, model: r.get(4)?, plate: r.get(5)?, vin: r.get(6)?, year: r.get(7)?,
            mileage: r.get(8)?,
            category: VehicleCategory::from_i64(r.get(9)?).unwrap_or(VehicleCategory::Other),
            energy: EnergyType::from_i64(r.get(10)?).unwrap_or(EnergyType::Diesel),
            status: VehicleStatus::from_i64(r.get(11)?).unwrap_or(VehicleStatus::InService),
            seats_sitting: r.get(12)?, seats_standing: r.get(13)?, euro_norm: r.get(14)?, notes: r.get(15)?,
            purchase_price: r.get(16)?, purchase_date: g_date(r, 17)?, wear: r.get(18)?, comfort: r.get(19)?, owner_id: r.get(20)?, doors: r.get(21)?, ct_due: g_date(r, 22)?, options: crate::options::decode(r.get(23)?),
        }))?;
    d.documents = query(c, "SELECT Id, VehicleId, Type, Label, DueDate, FilePath FROM Documents ORDER BY Id", |r| Ok(VehicleDocument {
        id: r.get(0)?, vehicle_id: r.get(1)?, doc_type: DocumentType::from_i64(r.get(2)?).unwrap_or(DocumentType::Other), label: r.get(3)?, due_date: g_date(r, 4)?, file_path: r.get(5)? }))?;
    d.interventions = query(c, "SELECT Id, VehicleId, Date, Type, Description, Workshop, Cost, Mileage, DowntimeDays FROM Interventions ORDER BY Id", |r| Ok(Intervention {
        id: r.get(0)?, vehicle_id: r.get(1)?, date: g_date_req(r, 2)?, kind: InterventionType::from_i64(r.get(3)?).unwrap_or(InterventionType::Preventive),
        description: r.get(4)?, workshop: r.get(5)?, cost: r.get(6)?, mileage: r.get(7)?, downtime_days: r.get(8)? }))?;
    d.plans = query(c, "SELECT Id, VehicleId, Task, EveryKm, EveryDays, LastDoneDate, LastDoneKm, Cost, Workshop FROM Plans ORDER BY Id", |r| Ok(MaintenancePlan {
        id: r.get(0)?, vehicle_id: r.get(1)?, task: r.get(2)?, every_km: r.get(3)?, every_days: r.get(4)?, last_done_date: g_date(r, 5)?, last_done_km: r.get(6)?, cost: r.get(7)?, workshop: r.get(8)? }))?;
    d.fuel = query(c, "SELECT Id, VehicleId, Date, Quantity, Amount, Mileage, FullTank FROM FuelEntries ORDER BY Id", |r| Ok(FuelEntry {
        id: r.get(0)?, vehicle_id: r.get(1)?, date: g_date_req(r, 2)?, quantity: r.get(3)?, amount: r.get(4)?, mileage: r.get(5)?, full_tank: r.get::<_, i64>(6)? != 0 }))?;
    d.breakdowns = query(c, "SELECT Id, VehicleId, Date, Description, Status, ResolvedDate FROM Breakdowns ORDER BY Id", |r| Ok(Breakdown {
        id: r.get(0)?, vehicle_id: r.get(1)?, date: g_date_req(r, 2)?, description: r.get(3)?,
        status: BreakdownStatus::from_i64(r.get(4)?).unwrap_or(BreakdownStatus::Open), resolved_date: g_date(r, 5)? }))?;
    Ok(d)
}

fn query<T>(c: &Connection, sql: &str, f: impl FnMut(&Row) -> rusqlite::Result<T>) -> DbResult<Vec<T>> {
    let mut st = c.prepare(sql).map_err(err)?;
    let rows = st.query_map([], f).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

// ---------- enregistrement ----------
fn existing_ids(tx: &Connection, table: &str) -> DbResult<Vec<i64>> { query(tx, &format!("SELECT Id FROM {table}"), |r| r.get(0)) }

fn delete_missing(tx: &Connection, table: &str, keep: &[i64]) -> DbResult<()> {
    for id in existing_ids(tx, table)? {
        if !keep.contains(&id) { tx.execute(&format!("DELETE FROM {table} WHERE Id = ?1"), params![id]).map_err(err)?; }
    }
    Ok(())
}

/// Écrit l'ensemble des données en une transaction (insertions, mises à jour, suppressions).
/// Les nouveaux enregistrements reçoivent leur identifiant. Retourne une erreur lisible si une ligne n'est pas rattachée.
pub fn save_all(conn: &mut Connection, d: &mut SpaceData) -> DbResult<()> {
    let tx = conn.transaction().map_err(err)?;

    // propriétaires
    delete_missing(&tx, "Owners", &d.owners.iter().map(|o| o.id).collect::<Vec<_>>())?;
    for o in d.owners.iter_mut() {
        let name = o.name.trim().to_string();
        let n = tx.execute("UPDATE Owners SET Name=?2, Contact=?3 WHERE Id=?1", params![o.id, name, norm(&o.contact)]).map_err(err)?;
        if o.id == 0 || n == 0 {
            if o.id == 0 { tx.execute("INSERT INTO Owners (Name, Contact) VALUES (?1, ?2)", params![name, norm(&o.contact)]).map_err(err)?; }
            else { tx.execute("INSERT INTO Owners (Id, Name, Contact) VALUES (?1, ?2, ?3)", params![o.id, name, norm(&o.contact)]).map_err(err)?; }
            if o.id == 0 { o.id = tx.last_insert_rowid(); }
        }
    }
    // véhicules
    delete_missing(&tx, "Vehicles", &d.vehicles.iter().map(|v| v.id).collect::<Vec<_>>())?;
    let owner_ids: Vec<i64> = d.owners.iter().map(|o| o.id).collect();
    for v in d.vehicles.iter_mut() {
        if let Some(o) = v.owner_id { if !owner_ids.contains(&o) { v.owner_id = None; } }
        let n = if v.id != 0 {
            tx.execute("UPDATE Vehicles SET Name=?2, FleetNumber=?3, Brand=?4, Model=?5, Plate=?6, Vin=?7, Year=?8, Mileage=?9, Category=?10, Energy=?11, Status=?12, SeatsSitting=?13, SeatsStanding=?14, EuroNorm=?15, Notes=?16, PurchasePrice=?17, PurchaseDate=?18, Wear=?19, Comfort=?20, OwnerId=?21, Doors=?22, CtDue=?23, Options=?24 WHERE Id=?1",
                rusqlite::params_from_iter(std::iter::once(rusqlite::types::Value::Integer(v.id)).chain(vec_values(&v.name, v)))).map_err(err)?
        } else { 0 };
        if n == 0 {
            let vals = vec_values(&v.name, v);
            if v.id == 0 {
                tx.execute("INSERT INTO Vehicles (Name, FleetNumber, Brand, Model, Plate, Vin, Year, Mileage, Category, Energy, Status, SeatsSitting, SeatsStanding, EuroNorm, Notes, PurchasePrice, PurchaseDate, Wear, Comfort, OwnerId, Doors, CtDue, Options) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23)",
                    rusqlite::params_from_iter(vals)).map_err(err)?;
                v.id = tx.last_insert_rowid();
            } else {
                tx.execute("INSERT INTO Vehicles (Id, Name, FleetNumber, Brand, Model, Plate, Vin, Year, Mileage, Category, Energy, Status, SeatsSitting, SeatsStanding, EuroNorm, Notes, PurchasePrice, PurchaseDate, Wear, Comfort, OwnerId, Doors, CtDue, Options) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24)",
                    rusqlite::params_from_iter(std::iter::once(rusqlite::types::Value::Integer(v.id)).chain(vals))).map_err(err)?;
            }
        }
    }

    // lignes rattachées à un véhicule : vérification
    let vids: Vec<i64> = d.vehicles.iter().map(|v| v.id).collect();
    let orphan = |id: i64| id == 0 || !vids.contains(&id);
    let bad = d.documents.iter().filter(|x| orphan(x.vehicle_id)).count() + d.plans.iter().filter(|x| orphan(x.vehicle_id)).count()
        + d.interventions.iter().filter(|x| orphan(x.vehicle_id)).count() + d.fuel.iter().filter(|x| orphan(x.vehicle_id)).count()
        + d.breakdowns.iter().filter(|x| orphan(x.vehicle_id)).count();
    if bad > 0 {
        return Err(format!("{bad} ligne(s) ne sont pas rattachées à un véhicule. Choisissez le véhicule dans la liste, ou supprimez la ligne."));
    }

    macro_rules! sync {
        ($table:literal, $vec:expr, $upd:literal, $ins:literal, $insid:literal, $vals:expr) => {{
            delete_missing(&tx, $table, &$vec.iter().map(|x| x.id).collect::<Vec<_>>())?;
            for x in $vec.iter_mut() {
                let vals: Vec<rusqlite::types::Value> = $vals(x);
                let n = if x.id != 0 {
                    tx.execute($upd, rusqlite::params_from_iter(std::iter::once(rusqlite::types::Value::Integer(x.id)).chain(vals.clone()))).map_err(err)?
                } else { 0 };
                if n == 0 {
                    if x.id == 0 { tx.execute($ins, rusqlite::params_from_iter(vals)).map_err(err)?; x.id = tx.last_insert_rowid(); }
                    else { tx.execute($insid, rusqlite::params_from_iter(std::iter::once(rusqlite::types::Value::Integer(x.id)).chain(vals))).map_err(err)?; }
                }
            }
        }};
    }
    use rusqlite::types::Value as V;
    let s = |o: &Option<String>| match norm(o) { Some(x) => V::Text(x), None => V::Null };
    let oi = |o: Option<i64>| match o { Some(x) => V::Integer(x), None => V::Null };
    let od = |o: Option<NaiveDate>| match o { Some(x) => V::Text(date_to_sql(x)), None => V::Null };

    sync!("Documents", d.documents, "UPDATE Documents SET VehicleId=?2, Type=?3, Label=?4, DueDate=?5, FilePath=?6 WHERE Id=?1",
        "INSERT INTO Documents (VehicleId, Type, Label, DueDate, FilePath) VALUES (?1,?2,?3,?4,?5)",
        "INSERT INTO Documents (Id, VehicleId, Type, Label, DueDate, FilePath) VALUES (?1,?2,?3,?4,?5,?6)",
        |x: &VehicleDocument| vec![V::Integer(x.vehicle_id), V::Integer(x.doc_type.as_i64()), s(&x.label), od(x.due_date), s(&x.file_path)]);
    sync!("Plans", d.plans, "UPDATE Plans SET VehicleId=?2, Task=?3, EveryKm=?4, EveryDays=?5, LastDoneDate=?6, LastDoneKm=?7, Cost=?8, Workshop=?9 WHERE Id=?1",
        "INSERT INTO Plans (VehicleId, Task, EveryKm, EveryDays, LastDoneDate, LastDoneKm, Cost, Workshop) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        "INSERT INTO Plans (Id, VehicleId, Task, EveryKm, EveryDays, LastDoneDate, LastDoneKm, Cost, Workshop) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        |x: &MaintenancePlan| vec![V::Integer(x.vehicle_id), V::Text(x.task.clone()), oi(x.every_km), oi(x.every_days), od(x.last_done_date), oi(x.last_done_km), match x.cost { Some(c) => V::Real(c), None => V::Null }, match norm(&x.workshop) { Some(w) => V::Text(w), None => V::Null }]);
    sync!("Interventions", d.interventions, "UPDATE Interventions SET VehicleId=?2, Date=?3, Type=?4, Description=?5, Workshop=?6, Cost=?7, Mileage=?8, DowntimeDays=?9 WHERE Id=?1",
        "INSERT INTO Interventions (VehicleId, Date, Type, Description, Workshop, Cost, Mileage, DowntimeDays) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        "INSERT INTO Interventions (Id, VehicleId, Date, Type, Description, Workshop, Cost, Mileage, DowntimeDays) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        |x: &Intervention| vec![V::Integer(x.vehicle_id), V::Text(date_to_sql(x.date)), V::Integer(x.kind.as_i64()), V::Text(x.description.clone()), s(&x.workshop), V::Real(x.cost), oi(x.mileage), V::Integer(x.downtime_days)]);
    sync!("FuelEntries", d.fuel, "UPDATE FuelEntries SET VehicleId=?2, Date=?3, Quantity=?4, Amount=?5, Mileage=?6, FullTank=?7 WHERE Id=?1",
        "INSERT INTO FuelEntries (VehicleId, Date, Quantity, Amount, Mileage, FullTank) VALUES (?1,?2,?3,?4,?5,?6)",
        "INSERT INTO FuelEntries (Id, VehicleId, Date, Quantity, Amount, Mileage, FullTank) VALUES (?1,?2,?3,?4,?5,?6,?7)",
        |x: &FuelEntry| vec![V::Integer(x.vehicle_id), V::Text(date_to_sql(x.date)), V::Real(x.quantity), V::Real(x.amount), V::Integer(x.mileage), V::Integer(x.full_tank as i64)]);
    sync!("Breakdowns", d.breakdowns, "UPDATE Breakdowns SET VehicleId=?2, Date=?3, Description=?4, Status=?5, ResolvedDate=?6 WHERE Id=?1",
        "INSERT INTO Breakdowns (VehicleId, Date, Description, Status, ResolvedDate) VALUES (?1,?2,?3,?4,?5)",
        "INSERT INTO Breakdowns (Id, VehicleId, Date, Description, Status, ResolvedDate) VALUES (?1,?2,?3,?4,?5,?6)",
        |x: &Breakdown| vec![V::Integer(x.vehicle_id), V::Text(date_to_sql(x.date)), V::Text(x.description.clone()), V::Integer(x.status.as_i64()), od(x.resolved_date)]);

    tx.commit().map_err(err)
}

/// Les 23 colonnes de Vehicles (hors Id), dans l'ordre des requêtes SQL.
fn vec_values(_n: &str, v: &Vehicle) -> Vec<rusqlite::types::Value> {
    use rusqlite::types::Value as V;
    let s = |o: &Option<String>| match norm(o) { Some(x) => V::Text(x), None => V::Null };
    let oi = |o: Option<i64>| match o { Some(x) => V::Integer(x), None => V::Null };
    vec![V::Text(v.name.trim().to_string()), s(&v.fleet_number), s(&v.brand), s(&v.model), s(&v.plate), s(&v.vin), oi(v.year), V::Integer(v.mileage),
        V::Integer(v.category.as_i64()), V::Integer(v.energy.as_i64()), V::Integer(v.status.as_i64()), oi(v.seats_sitting), oi(v.seats_standing),
        s(&v.euro_norm), s(&v.notes), match v.purchase_price { Some(x) => V::Real(x), None => V::Null },
        match v.purchase_date { Some(x) => V::Text(date_to_sql(x)), None => V::Null }, oi(v.wear), oi(v.comfort), oi(v.owner_id), oi(v.doors), match v.ct_due { Some(x) => V::Text(date_to_sql(x)), None => V::Null }, match crate::options::encode(&v.options) { Some(x) => V::Text(x), None => V::Null }]
}
