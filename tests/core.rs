use chrono::NaiveDate;
use parcora::alerts::*;
use parcora::backup;
use parcora::catalog;
use parcora::costs;
use parcora::csv_import;
use parcora::db::*;
use parcora::models::*;
use parcora::settings::AppSettings;
use parcora::update::*;

fn d(y: i32, m: u32, day: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, day).unwrap() }

#[test]
fn document_level() {
    let today = d(2026, 12, 2);
    for (offset, expected) in [(-1, AlertLevel::Overdue), (0, AlertLevel::Soon), (30, AlertLevel::Soon), (31, AlertLevel::Ok)] {
        assert_eq!(level_for(today + chrono::Duration::days(offset), today, 30), expected, "offset {offset}");
    }
}

#[test]
fn save_and_reload_roundtrip_with_ids() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpaceStore::new(dir.path()).unwrap();
    let mut conn = store.open(Space::Fleet).unwrap();
    let mut data = SpaceData::default();
    data.vehicles.push(Vehicle { brand: Some("Heuliez Bus".into()), model: Some("GX 337".into()), fleet_number: Some("214".into()), mileage: 99_500, category: VehicleCategory::UrbanBus, ..Default::default() });
    save_all(&mut conn, &mut data).unwrap();
    assert!(data.vehicles[0].id > 0);
    let vid = data.vehicles[0].id;
    data.documents.push(VehicleDocument { vehicle_id: vid, doc_type: DocumentType::TechnicalInspection, due_date: Some(d(2026, 12, 14)), ..Default::default() });
    data.fuel.push(FuelEntry { vehicle_id: vid, quantity: 50.0, amount: 80.5, mileage: 1000, ..Default::default() });
    save_all(&mut conn, &mut data).unwrap();

    let back = store.load(Space::Fleet).unwrap();
    assert_eq!(back.vehicles.len(), 1);
    assert_eq!(back.vehicles[0].display(), "214 - Heuliez Bus GX 337");
    assert_eq!(back.documents[0].due_date, Some(d(2026, 12, 14)));
    assert_eq!(back.fuel[0].amount, 80.5);

    // suppression en cascade
    data.vehicles.clear(); data.documents.clear(); data.fuel.clear();
    save_all(&mut conn, &mut data).unwrap();
    let back = store.load(Space::Fleet).unwrap();
    assert!(back.vehicles.is_empty() && back.documents.is_empty() && back.fuel.is_empty());
}

#[test]
fn orphan_rows_are_rejected_with_a_clear_message() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpaceStore::new(dir.path()).unwrap();
    let mut conn = store.open(Space::Fleet).unwrap();
    let mut data = SpaceData::default();
    data.documents.push(VehicleDocument::default());
    let e = save_all(&mut conn, &mut data).unwrap_err();
    assert!(e.contains("rattachées à un véhicule"));
}

#[test]
fn reads_a_database_created_by_the_csharp_version() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpaceStore::new(dir.path()).unwrap();
    {
        // Schéma et formats tels qu'écrits par Entity Framework Core (dates "yyyy-MM-dd HH:mm:ss", énumérations en entiers).
        let c = rusqlite::Connection::open(store.db_path(Space::Personal)).unwrap();
        c.execute_batch(r#"
            CREATE TABLE Owners (Id INTEGER NOT NULL CONSTRAINT PK_Owners PRIMARY KEY AUTOINCREMENT, Name TEXT NOT NULL, Contact TEXT NULL);
            CREATE TABLE Vehicles (Id INTEGER NOT NULL CONSTRAINT PK_Vehicles PRIMARY KEY AUTOINCREMENT, Name TEXT NOT NULL, FleetNumber TEXT NULL, Brand TEXT NULL, Model TEXT NULL, Plate TEXT NULL, Vin TEXT NULL, Year INTEGER NULL, Mileage INTEGER NOT NULL, Category INTEGER NOT NULL, Energy INTEGER NOT NULL, Status INTEGER NOT NULL, SeatsSitting INTEGER NULL, SeatsStanding INTEGER NULL, EuroNorm TEXT NULL, Notes TEXT NULL, PurchasePrice REAL NULL, PurchaseDate TEXT NULL, Wear INTEGER NULL, Comfort INTEGER NULL, OwnerId INTEGER NULL);
            CREATE TABLE Documents (Id INTEGER NOT NULL CONSTRAINT PK_Documents PRIMARY KEY AUTOINCREMENT, VehicleId INTEGER NOT NULL, Type INTEGER NOT NULL, Label TEXT NULL, DueDate TEXT NULL, FilePath TEXT NULL);
            INSERT INTO Owners (Name) VALUES ('Alice');
            INSERT INTO Vehicles (Name, Brand, Mileage, Category, Energy, Status, PurchaseDate, OwnerId) VALUES ('Clio', 'Renault', 120000, 0, 1, 0, '2020-05-17 00:00:00', 1);
            INSERT INTO Documents (VehicleId, Type, DueDate) VALUES (1, 1, '2027-01-31 00:00:00');
        "#).unwrap();
    }
    let data = store.load(Space::Personal).unwrap(); // open_db complète le schéma manquant sans toucher aux données
    assert_eq!(data.owners[0].name, "Alice");
    let v = &data.vehicles[0];
    assert_eq!((v.name.as_str(), v.mileage, v.category, v.energy), ("Clio", 120000, VehicleCategory::Car, EnergyType::Petrol));
    assert_eq!(v.purchase_date, Some(d(2020, 5, 17)));
    assert_eq!(data.documents[0].doc_type, DocumentType::Insurance);
    assert_eq!(data.documents[0].due_date, Some(d(2027, 1, 31)));
}

#[test]
fn alerts_list_documents_and_plans() {
    let today = d(2026, 12, 2);
    let mut data = SpaceData::default();
    data.vehicles.push(Vehicle { id: 1, name: "Bus".into(), fleet_number: Some("214".into()), mileage: 99_500, category: VehicleCategory::UrbanBus, ..Default::default() });
    data.documents.push(VehicleDocument { vehicle_id: 1, doc_type: DocumentType::TechnicalInspection, due_date: Some(today + chrono::Duration::days(12)), ..Default::default() });
    data.documents.push(VehicleDocument { vehicle_id: 1, doc_type: DocumentType::Insurance, due_date: Some(today + chrono::Duration::days(200)), ..Default::default() });
    data.plans.push(MaintenancePlan { vehicle_id: 1, task: "Vidange".into(), every_km: Some(20_000), last_done_km: Some(80_000), ..Default::default() });
    let alerts = compute(&data, today, 30, 1000);
    assert_eq!(alerts.len(), 2);
    assert!(alerts.iter().any(|a| a.what.starts_with("Entretien") && a.level == AlertLevel::Soon));
    assert!(alerts.iter().any(|a| a.what == "Contrôle technique" && a.days_left == Some(12)));
}

#[test]
fn consumption_and_cost_per_km() {
    let mut data = SpaceData::default();
    data.vehicles.push(Vehicle { id: 1, ..Default::default() });
    data.fuel.push(FuelEntry { vehicle_id: 1, date: d(2026, 1, 1), quantity: 50.0, amount: 80.0, mileage: 1000, ..Default::default() });
    data.fuel.push(FuelEntry { vehicle_id: 1, date: d(2026, 2, 1), quantity: 30.0, amount: 48.0, mileage: 1500, ..Default::default() });
    data.interventions.push(Intervention { vehicle_id: 1, date: d(2026, 1, 15), cost: 152.0, mileage: Some(1200), ..Default::default() });
    let c = costs::for_vehicle(&data, 1, None, None);
    assert!((c.consumption_per_100.unwrap() - 6.0).abs() < 1e-9);
    assert_eq!(c.distance_km, 500);
    assert!((c.cost_per_km.unwrap() - 0.56).abs() < 1e-9);
}

#[test]
fn backup_and_restore_round_trip_and_auto_backup_once_per_day() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpaceStore::new(dir.path()).unwrap();
    let mut conn = store.open(Space::Personal).unwrap();
    let mut data = SpaceData::default();
    data.owners.push(Owner { name: "Alice".into(), ..Default::default() });
    save_all(&mut conn, &mut data).unwrap();
    let now = d(2026, 12, 2).and_hms_opt(9, 0, 0).unwrap();
    let zip = backup::backup(&store, &dir.path().join("bk"), now).unwrap();
    data.owners.push(Owner { name: "Bob".into(), ..Default::default() });
    save_all(&mut conn, &mut data).unwrap();
    drop(conn);
    backup::restore(&store, &zip).unwrap();
    assert_eq!(store.load(Space::Personal).unwrap().owners.len(), 1);

    let bk = dir.path().join("auto");
    assert!(backup::auto_backup(&store, &bk, now, 10).unwrap().is_some());
    assert!(backup::auto_backup(&store, &bk, d(2026, 12, 2).and_hms_opt(18, 0, 0).unwrap(), 10).unwrap().is_none());
    assert!(backup::auto_backup(&store, &bk, d(2026, 12, 3).and_hms_opt(8, 0, 0).unwrap(), 1).unwrap().is_some());
    assert_eq!(std::fs::read_dir(&bk).unwrap().count(), 1, "ne garde que la dernière");
}

#[test]
fn csv_import_semicolon_accents_and_errors() {
    let csv = "Nom;Marque;Modèle;Immatriculation;Année;Kilométrage;Catégorie;Énergie\n\
               Bus 1;Heuliez;GX337;AB-123-CD;2019;245 000;Bus urbain;GNV\n\
               \"Car, grand\";Setra;S516;EF-456-GH;abcd;10;Autocar;Diesel\n\
               ;;;;;;;\n";
    let r = csv_import::import_vehicles(csv, VehicleCategory::Other);
    assert_eq!(r.vehicles.len(), 2);
    assert_eq!(r.vehicles[0].mileage, 245000);
    assert_eq!(r.vehicles[0].energy, EnergyType::Cng);
    assert_eq!(r.vehicles[1].category, VehicleCategory::Coach);
    assert_eq!(r.vehicles[1].name, "Car, grand");
    assert!(r.errors.iter().any(|e| e.contains("année invalide")));
}

#[test]
fn settings_round_trip_and_csharp_compatible_json() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = AppSettings::default(); s.theme = "Dark".into(); s.warn_days = 15; s.save(dir.path()).unwrap();
    assert!(AppSettings::load(dir.path()).is_dark());
    assert_eq!(AppSettings::load(dir.path()).warn_days, 15);
    // fichier écrit par la version C#, avec BOM
    std::fs::write(AppSettings::path_for(dir.path()), "\u{feff}{\"Theme\":\"Dark\",\"WarnDays\":7,\"AutoBackup\":false}").unwrap();
    let l = AppSettings::load(dir.path());
    assert_eq!((l.warn_days, l.auto_backup, l.warn_km), (7, false, 1000));
}

#[test]
fn catalog_depends_on_category() {
    let urban = catalog::brands(VehicleCategory::UrbanBus);
    assert!(urban.contains(&"Heuliez Bus".to_string()) && urban.contains(&"Mercedes-Benz".to_string()) && !urban.contains(&"Sunsundegui".to_string()));
    let coach = catalog::brands(VehicleCategory::Coach);
    assert!(coach.contains(&"Setra".to_string()) && !coach.contains(&"Heuliez Bus".to_string()));
    assert!(catalog::models(VehicleCategory::UrbanBus, Some("mercedes-benz")).contains(&"Citaro".to_string()));
    assert!(catalog::models(VehicleCategory::Coach, Some("Mercedes-Benz")).contains(&"Tourismo".to_string()));
    assert!(catalog::models(VehicleCategory::ServiceVehicle, Some("Renault")).contains(&"Master".to_string()));
    assert!(catalog::models(VehicleCategory::Coach, Some("Inconnue")).is_empty());
    for c in [VehicleCategory::UrbanBus, VehicleCategory::ArticulatedBus, VehicleCategory::Midibus, VehicleCategory::Coach, VehicleCategory::ServiceVehicle] {
        assert!(!catalog::brands(c).is_empty(), "{c:?}");
    }
}

#[test]
fn display_without_name() {
    let v = Vehicle { fleet_number: Some("214".into()), brand: Some("Heuliez Bus".into()), model: Some("GX 337".into()), plate: Some("AB-123-CD".into()), ..Default::default() };
    assert_eq!(v.display(), "214 - Heuliez Bus GX 337 (AB-123-CD)");
    assert_eq!(Vehicle::default().display(), "Véhicule 0");
}

#[test]
fn parses_latest_release_and_compares_versions() {
    let json = r#"{"tag_name":"v0.3.0","draft":false,"body":"Notes","assets":[
        {"name":"autre.zip","browser_download_url":"https://x/autre.zip"},
        {"name":"Parcora-0.3.0-win-x64.exe","browser_download_url":"https://x/Parcora-0.3.0-win-x64.exe","digest":"sha256:ABCDEF"}]}"#;
    let r = parse_latest(json).unwrap();
    assert_eq!(r.version, Version(0, 3, 0));
    assert_eq!(r.asset_name, "Parcora-0.3.0-win-x64.exe");
    assert_eq!(r.sha256.as_deref(), Some("ABCDEF"));
    assert!(parse_latest(r#"{"tag_name":"v1.0.0","assets":[]}"#).is_none());
    assert!(parse_latest(r#"{"tag_name":"abc","assets":[]}"#).is_none());
    for (l, c, exp) in [("0.2.0", "0.1.1", true), ("0.1.1", "0.1.1", false), ("0.1.10", "0.1.9", true), ("0.1.0", "0.1.1", false), ("1.0.0", "0.9.9", true)] {
        assert_eq!(is_newer(&Version::parse(&format!("v{l}")).unwrap(), &Version::parse(c).unwrap()), exp, "{l} vs {c}");
    }
}

#[test]
fn enum_numbers_match_the_csharp_version() {
    assert_eq!(VehicleCategory::UrbanBus.as_i64(), 3);
    assert_eq!(VehicleCategory::Coach.as_i64(), 6);
    assert_eq!(EnergyType::Hydrogen.as_i64(), 5);
    assert_eq!(DocumentType::Tachograph.as_i64(), 3);
    assert_eq!(BreakdownStatus::Resolved.as_i64(), 2);
}
