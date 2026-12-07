use chrono::NaiveDate;
use parcora::attachments;
use parcora::backup;
use parcora::db::*;
use parcora::excel::{self, Cell};
use parcora::models::*;
use parcora::pdf;
use parcora::reminders;
use parcora::settings::AppSettings;

fn d(y: i32, m: u32, day: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, day).unwrap() }

fn sample() -> SpaceData {
    let mut data = SpaceData::default();
    data.vehicles.push(Vehicle { id: 1, fleet_number: Some("214".into()), brand: Some("Heuliez Bus".into()), model: Some("GX 337".into()), plate: Some("AB-123-CD".into()), year: Some(2019), mileage: 245_000, category: VehicleCategory::UrbanBus, energy: EnergyType::Cng, seats_sitting: Some(30), ..Default::default() });
    data.vehicles.push(Vehicle { id: 2, fleet_number: Some("215".into()), brand: Some("Mercedes-Benz".into()), model: Some("Citaro".into()), mileage: 1000, category: VehicleCategory::UrbanBus, ..Default::default() });
    data.documents.push(VehicleDocument { vehicle_id: 1, doc_type: DocumentType::TechnicalInspection, due_date: Some(d(2026, 12, 14)), ..Default::default() });
    data.plans.push(MaintenancePlan { vehicle_id: 1, task: "Vidange".into(), every_km: Some(20_000), last_done_km: Some(226_000), ..Default::default() });
    data.interventions.push(Intervention { vehicle_id: 1, date: d(2026, 11, 22), kind: InterventionType::Corrective, description: "Freins avant & arrière".into(), cost: 640.0, mileage: Some(244_500), ..Default::default() });
    data.fuel.push(FuelEntry { vehicle_id: 1, date: d(2026, 11, 12), quantity: 120.0, amount: 190.0, mileage: 244_000, ..Default::default() });
    data.fuel.push(FuelEntry { vehicle_id: 1, date: d(2026, 11, 30), quantity: 115.0, amount: 180.0, mileage: 245_000, ..Default::default() });
    data.breakdowns.push(Breakdown { vehicle_id: 1, description: "Porte arrière bloquée".into(), ..Default::default() });
    data
}

#[test]
fn attachments_are_copied_into_the_data_folder_and_resolved() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("Carte grise (copie).pdf");
    std::fs::write(&src, b"%PDF-test").unwrap();
    let now = d(2026, 12, 2).and_hms_opt(10, 30, 5).unwrap();
    let rel = attachments::attach(dir.path(), Space::Fleet, &src, now).unwrap();
    assert!(rel.starts_with("pieces-jointes/transport/20261202103005-Carte_grise__copie_.pdf"), "{rel}");
    assert_eq!(std::fs::read(attachments::resolve(dir.path(), &rel)).unwrap(), b"%PDF-test");
    assert!(attachments::is_managed(&rel));
    assert_eq!(attachments::display_name(&rel), "Carte_grise__copie_.pdf");
    let rel2 = attachments::attach(dir.path(), Space::Fleet, &src, now).unwrap();
    assert_ne!(rel, rel2, "un second ajout ne doit pas écraser le premier");
    // anciens chemins absolus saisis à la main
    assert_eq!(attachments::resolve(dir.path(), src.to_str().unwrap()), src);
    assert!(attachments::attach(dir.path(), Space::Fleet, &dir.path().join("absent.pdf"), now).is_err());
}

#[test]
fn backups_include_attachments_and_restore_them_safely() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpaceStore::new(dir.path()).unwrap();
    drop(store.open(Space::Fleet).unwrap());
    let src = dir.path().join("facture.pdf"); std::fs::write(&src, b"contenu").unwrap();
    let now = d(2026, 12, 2).and_hms_opt(9, 0, 0).unwrap();
    let rel = attachments::attach(dir.path(), Space::Fleet, &src, now).unwrap();
    let zip = backup::backup(&store, &dir.path().join("bk"), now).unwrap();
    std::fs::remove_dir_all(dir.path().join("pieces-jointes")).unwrap();
    backup::restore(&store, &zip).unwrap();
    assert_eq!(std::fs::read(attachments::resolve(dir.path(), &rel)).unwrap(), b"contenu");
}

#[test]
fn excel_export_then_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("export.xlsx");
    let data = sample();
    let sheets = excel::all_sheets(Space::Fleet, &data, d(2026, 12, 2), 30, 1000);
    assert_eq!(sheets.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Véhicules", "Documents", "Plan d'entretien", "Interventions", "Carburant", "Pannes", "Échéances", "Coûts"]);
    excel::write_xlsx(&path, &sheets).unwrap();
    let rows = excel::read_rows(&path).unwrap();
    assert_eq!(rows[0][0], "N° parc");
    assert_eq!(rows[1][0], "214");
    assert_eq!(rows[1][2], "Heuliez Bus");
    assert_eq!(rows[1][7], "245000");
    assert_eq!(excel::all_sheets(Space::Game, &data, d(2026, 12, 2), 30, 1000).len(), 1);
}

#[test]
fn excel_file_can_be_imported_as_vehicles() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("parc.xlsx");
    let sheet = excel::Sheet { name: "Parc".into(), headers: ["Marque", "Modèle", "Immatriculation", "Année", "Kilométrage", "Catégorie", "Énergie"].iter().map(|s| s.to_string()).collect(),
        rows: vec![vec![Cell::Text("Setra".into()), Cell::Text("S 516 HD".into()), Cell::Text("EF-456-GH".into()), Cell::Int(2018), Cell::Int(410_000), Cell::Text("Autocar".into()), Cell::Text("Diesel".into())],
                   vec![Cell::Text("Renault".into()), Cell::Text("Master".into()), Cell::Empty, Cell::Text("abc".into()), Cell::Empty, Cell::Text("Véhicule de service".into()), Cell::Empty]] };
    excel::write_xlsx(&path, &[sheet]).unwrap();
    let r = parcora::csv_import::import_rows(excel::read_rows(&path).unwrap(), VehicleCategory::UrbanBus);
    assert_eq!(r.vehicles.len(), 2);
    assert_eq!((r.vehicles[0].year, r.vehicles[0].mileage, r.vehicles[0].category), (Some(2018), 410_000, VehicleCategory::Coach));
    assert_eq!(r.vehicles[1].category, VehicleCategory::ServiceVehicle);
    assert!(r.errors.iter().any(|e| e.contains("année invalide")));
}

#[test]
fn pdf_report_and_vehicle_sheet_are_written() {
    let dir = tempfile::tempdir().unwrap();
    let data = sample();
    let report = dir.path().join("rapport.pdf");
    pdf::space_report(&report, Space::Fleet, &data, d(2026, 12, 2), 30, 1000, "0.4.0").unwrap();
    let fiche = dir.path().join("fiche.pdf");
    pdf::vehicle_sheet(&fiche, Space::Fleet, &data, 1, d(2026, 12, 2), "0.4.0").unwrap();
    for p in [&report, &fiche] {
        let bytes = std::fs::read(p).unwrap();
        assert!(bytes.starts_with(b"%PDF-") && bytes.len() > 1500, "{p:?}");
    }
    // beaucoup de lignes : le rapport passe sur plusieurs pages sans erreur
    let mut big = sample();
    for i in 0..200 { big.vehicles.push(Vehicle { id: 100 + i, fleet_number: Some(format!("{}", 1000 + i)), brand: Some("MAN".into()), model: Some("Lion's City".into()), ..Default::default() }); }
    pdf::space_report(&dir.path().join("grand.pdf"), Space::Fleet, &big, d(2026, 12, 2), 30, 1000, "0.4.0").unwrap();
    assert!(pdf::vehicle_sheet(&dir.path().join("x.pdf"), Space::Fleet, &data, 999, d(2026, 12, 2), "0.4.0").is_err());
}

#[test]
fn reminders_summary_dedup_and_encoding() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpaceStore::new(dir.path()).unwrap();
    let mut conn = store.open(Space::Fleet).unwrap();
    let mut data = sample();
    for v in data.vehicles.iter_mut() { v.id = 0; }
    data.documents.clear(); data.plans.clear(); data.interventions.clear(); data.fuel.clear(); data.breakdowns.clear();
    save_all(&mut conn, &mut data).unwrap();
    let vid = data.vehicles[0].id;
    data.documents.push(VehicleDocument { vehicle_id: vid, doc_type: DocumentType::TechnicalInspection, due_date: Some(d(2026, 12, 1)), ..Default::default() });
    data.documents.push(VehicleDocument { vehicle_id: vid, doc_type: DocumentType::Insurance, due_date: Some(d(2026, 12, 10)), ..Default::default() });
    save_all(&mut conn, &mut data).unwrap();
    drop(conn);

    let settings = AppSettings { reminders_enabled: true, ..Default::default() };
    let list = reminders::collect(&store, &settings, d(2026, 12, 2));
    let (title, body) = reminders::summary(&list).unwrap();
    assert!(title.contains("2 échéance(s)") && title.contains("1 dépassée(s)"), "{title}");
    assert!(body.contains("Contrôle technique") && body.contains("dépassé de 1 j"), "{body}");
    assert!(reminders::summary(&[]).is_none());

    assert!(!reminders::already_sent_today(dir.path(), d(2026, 12, 2)));
    reminders::mark_sent(dir.path(), d(2026, 12, 2));
    assert!(reminders::already_sent_today(dir.path(), d(2026, 12, 2)));
    assert!(!reminders::already_sent_today(dir.path(), d(2026, 12, 3)));

    // le script de notification échappe les caractères spéciaux ; l'encodage base64 UTF-16 est celui attendu par PowerShell
    let script = reminders::toast_script("A & B <x>", "l'ligne\n2");
    assert!(script.contains("A &amp; B &lt;x&gt;") && script.contains("l''ligne&#10;2"));
    assert_eq!(reminders::encode_powershell("Hi"), "SABpAA==");
}

#[test]
fn transport_manager_excel_columns_are_imported() {
    use parcora::models::*;
    let rows = parcora::excel::read_rows(std::path::Path::new("tests/data/tm_fil_bleu.xlsx")).unwrap();
    let r = parcora::csv_import::import_rows(rows, VehicleCategory::UrbanBus);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(r.vehicles.len(), 34);
    let v = &r.vehicles[0];
    assert_eq!(v.fleet_number.as_deref(), Some("290"));
    assert_eq!((v.brand.as_deref(), v.model.as_deref()), (Some("Vanhool"), Some("New A360")));
    assert_eq!((v.seats_sitting, v.doors, v.energy), (Some(115), Some(2), EnergyType::Diesel));
    assert_eq!(v.ct_due, chrono::NaiveDate::from_ymd_opt(2026, 11, 3));
    assert!(r.vehicles.iter().any(|v| v.notes.as_deref().map_or(false, |n| n.starts_with("ex fil Rouge"))));
    assert!(r.vehicles.iter().any(|v| v.energy == EnergyType::Cng));
    // aller-retour base de données (colonne Portes)
    let dir = std::env::temp_dir().join(format!("parcora-tm-{}", std::process::id()));
    let store = parcora::db::SpaceStore::new(dir.clone()).unwrap();
    let mut conn = store.open(Space::Game).unwrap();
    let mut d = SpaceData::default(); d.vehicles = r.vehicles;
    parcora::db::save_all(&mut conn, &mut d).unwrap();
    let back = parcora::db::load_all(&conn).unwrap();
    assert_eq!(back.vehicles[0].doors, Some(2));
    assert_eq!(back.vehicles[0].ct_due, chrono::NaiveDate::from_ymd_opt(2026, 11, 3));
    let al = parcora::alerts::compute(&back, chrono::NaiveDate::from_ymd_opt(2026, 10, 25).unwrap(), 30, 1000);
    assert!(al.iter().any(|a| a.what == "Contrôle technique" && a.days_left == Some(9)));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn vehicle_options_roundtrip_and_summary() {
    use parcora::{models::*, options};
    let dir = std::env::temp_dir().join(format!("parcora-opt-{}", std::process::id()));
    let store = parcora::db::SpaceStore::new(dir.clone()).unwrap();
    let mut conn = store.open(Space::Game).unwrap();
    let mut v = Vehicle { fleet_number: Some("301".into()), ..Vehicle::default() };
    options::set(&mut v.options, "tissu", Some("Tissu 5".into()));
    options::set(&mut v.options, "tissu_couleur", Some("Gris".into()));
    options::set_multi(&mut v.options, "atelier", vec!["Wifi".into(), "Radio FM".into()]);
    let mut d = SpaceData::default(); d.vehicles = vec![v];
    parcora::db::save_all(&mut conn, &mut d).unwrap();
    let back = parcora::db::load_all(&conn).unwrap();
    let o = &back.vehicles[0].options;
    assert_eq!(o.get("tissu_couleur").map(String::as_str), Some("Gris"));
    assert_eq!(options::multi(o, "atelier"), vec!["Wifi", "Radio FM"]);
    assert_eq!(options::count(o), 4);
    assert!(options::linked_values("tissu", "Tissu 5").contains(&"Multicolor"));
    assert!(options::summary(o).contains("Personnalisation - Couleur du tissu : Gris"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn pdf_pages_are_rendered_for_preview() {
    use parcora::models::*;
    let dir = std::env::temp_dir().join(format!("parcora-prev-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rapport.pdf");
    let mut d = SpaceData::default();
    d.vehicles.push(Vehicle { id: 1, brand: Some("Renault".into()), model: Some("Clio".into()), ..Vehicle::default() });
    parcora::pdf::space_report(&path, Space::Personal, &d, chrono::NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(), 30, 1000, "test").unwrap();
    let bytes = std::fs::read(&path).unwrap();
    assert!(parcora::preview::page_count(&bytes).unwrap() >= 1);
    let png = parcora::preview::render_page(&bytes, 0, 1.0).unwrap();
    assert_eq!(&png[..4], b"\x89PNG");
    assert!(parcora::preview::render_page(&bytes, 99, 1.0).is_err());
    assert_eq!(parcora::preview::kind_of("pieces-jointes/x/a.PDF"), parcora::preview::Kind::Pdf);
    assert!(parcora::preview::page_count(b"pas un pdf").is_err());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn personal_interventions_are_merged_into_maintenance_plans() {
    use parcora::models::*;
    let mut d = SpaceData::default();
    d.vehicles.push(Vehicle { id: 1, name: "Clio".into(), mileage: 50_000, ..Vehicle::default() });
    let day = chrono::NaiveDate::from_ymd_opt(2026, 3, 10).unwrap();
    d.interventions.push(Intervention { id: 5, vehicle_id: 1, date: day, description: "Vidange".into(), workshop: Some("Garage Martin".into()), cost: 120.0, mileage: Some(48_000), ..Intervention::default() });
    let before = parcora::costs::for_vehicle(&d, 1, None, None).maintenance;
    assert_eq!(d.merge_interventions_into_plans(), 1);
    assert!(d.interventions.is_empty());
    let p = &d.plans[0];
    assert_eq!((p.task.as_str(), p.last_done_date, p.last_done_km, p.cost), ("Vidange", Some(day), Some(48_000), Some(120.0)));
    assert_eq!(p.workshop.as_deref(), Some("Garage Martin"));
    // le tableau de bord (coûts) ne change pas
    assert_eq!(parcora::costs::for_vehicle(&d, 1, None, None).maintenance, before);
    // une ligne sans périodicité ne génère jamais d'alerte
    assert!(parcora::alerts::compute(&d, chrono::NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(), 30, 1000).is_empty());
}

#[test]
fn personal_catalog_and_logos() {
    use parcora::models::VehicleCategory as C;
    use parcora::personal_catalog as cat;
    let brands = cat::brand_names();
    assert!(brands.len() >= 130, "{} marques", brands.len());
    assert_eq!(cat::category_of("MAN", "TGE"), Some(C::Van));
    assert_eq!(cat::category_of("Iveco", "Daily"), Some(C::Van));
    assert_eq!(cat::category_of("DAF", "XF"), Some(C::Van));
    assert!(brands.iter().all(|b| !cat::models_of(b).is_empty()), "marque sans modèle");
    assert_eq!(cat::category_of("Renault", "Clio"), Some(C::Car));
    assert_eq!(cat::category_of("Kawasaki", "Z650"), Some(C::Motorcycle));
    assert_eq!(cat::category_of("Peugeot", "Boxer"), Some(C::Van));
    assert!(cat::categories_of("Peugeot").len() == 3);
    assert!(cat::models_of("Renault").len() > 100);
    assert!(parcora::logos_data::logo_bytes("renault").is_some());
    assert!(parcora::logos_data::logo_bytes("citroën").is_some());
    assert!(parcora::logos_data::logo_bytes("inconnue").is_none());
}

#[test]
fn bus_catalog_for_transport_manager_wizard() {
    use parcora::models::VehicleCategory as C;
    let brands = parcora::catalog::bus_brands();
    assert!(brands.contains(&"Solaris") && brands.contains(&"Iveco Bus"));
    let m = parcora::catalog::bus_models("Setra");
    assert!(m.iter().any(|(n, c)| *n == "S 415 GT" && *c == C::Coach));
    assert!(parcora::catalog::bus_models("Inconnue").is_empty());
}

#[test]
fn transport_manager_page_import() {
    let html = String::from_utf8_lossy(&std::fs::read("tests/data/tm_vehicules.htm").unwrap()).to_string();
    let r = parcora::tm_page::import_html(&html, parcora::models::VehicleCategory::UrbanBus);
    assert_eq!(r.vehicles.len(), 39, "erreurs : {:?}", r.errors);
    assert!(r.errors.is_empty(), "avertissements : {:?}", r.errors);
    let v = &r.vehicles[0];
    assert_eq!(v.fleet_number.as_deref(), Some("397"));
    assert_eq!(v.brand.as_deref(), Some("Van Hool"));
    assert_eq!(v.model.as_deref(), Some("New AG300"));
    assert_eq!(v.mileage, 242037);
    assert_eq!(v.energy, parcora::models::EnergyType::Hybrid);
    assert_eq!(v.ct_due, chrono::NaiveDate::from_ymd_opt(2027, 3, 15));
    let n = r.vehicles.iter().find(|v| v.fleet_number.as_deref() == Some("0103 - NUIT")).unwrap();
    assert_eq!(n.energy, parcora::models::EnergyType::Cng);
    assert!(parcora::tm_page::import_html("<html></html>", parcora::models::VehicleCategory::UrbanBus).vehicles.is_empty());
}

#[test]
fn transport_manager_fiche_options() {
    let html = String::from_utf8_lossy(&std::fs::read("tests/data/tm_fiche_051E.htm").unwrap()).to_string();
    let mut v = Vehicle { fleet_number: Some("051 E".into()), ..Vehicle::default() };
    assert_eq!(parcora::tm_page::apply_fiche(&mut v, &html), None);
    let o = |k: &str| v.options.get(k).cloned();
    assert_eq!(v.seats_sitting, Some(88));
    assert_eq!(v.doors, Some(2));
    assert_eq!(o("portes_type").as_deref(), Some("2 portes électriques"));
    assert_eq!(o("plateforme").as_deref(), Some("Électrique"));
    assert_eq!(o("clim").as_deref(), Some("Climatisation"));
    assert_eq!(o("precablage").as_deref(), Some("Oui"));
    assert_eq!(o("vitre_anti").as_deref(), Some("Non"));
    assert_eq!(o("agenouillement").as_deref(), Some("Oui"));
    assert_eq!(parcora::options::multi(&v.options, "atelier"), vec!["Panneau de pub arrière", "Panneau de pub avant", "Panneau de pub latéral", "Radio FM"]);
    assert!(parcora::options::multi(&v.options, "saeiv").is_empty());
    assert_eq!(parcora::options::multi(&v.options, "billettique"), vec!["Oblitérateur"]);
    for f in ["giro_avant_type", "giro_lateral_type", "giro_arriere_type"] { assert_eq!(o(f).as_deref(), Some("Diodes blanches"), "{f}"); }
    assert_eq!(o("siege").as_deref(), Some("Type 4"));
    assert_eq!(o("tissu").as_deref(), Some("Tissu 4"));
    assert_eq!(o("tissu_couleur").as_deref(), Some("Vert"));
    assert_eq!(o("barres").as_deref(), Some("Blanc"));
    println!("sol = {:?} / {:?}", o("sol"), o("sol_couleur"));
    assert!(o("sol").is_some() && o("sol_couleur").is_some());
}

#[test]
fn transport_manager_browser_folder_import() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("liste.htm"), std::fs::read("tests/data/tm_vehicules.htm").unwrap()).unwrap();
    std::fs::write(dir.path().join("fiche-57497.htm"), std::fs::read("tests/data/tm_fiche_051E.htm").unwrap()).unwrap();
    let r = parcora::tm_page::import_dir(dir.path(), VehicleCategory::UrbanBus);
    assert_eq!(r.vehicles.len(), 39);
    assert!(r.update);
    let a = r.vehicles.iter().find(|v| v.fleet_number.as_deref() == Some("051 E")).unwrap();
    assert_eq!((a.seats_sitting, a.doors), (Some(88), Some(2)));
    assert!(a.options.get("tissu").is_some());
    assert!(r.errors.iter().any(|e| e.contains("interrompue")), "marqueur de fin absent : {:?}", r.errors);
    assert_eq!(r.errors.iter().filter(|e| e.contains("fiche non récupérée")).count(), 38);
}

#[test]
fn transport_manager_fiche_option_non() {
    let html = String::from_utf8_lossy(&std::fs::read("tests/data/tm_fiche_051E.htm").unwrap()).to_string();
    let html = html.replace(r#"<li>Agenouillement :  <img alt="Agenouillement" src="https://transport-manager.net/assets/img/opt/agenouillement.png" width="20" /><br> </li>"#, "<li>Agenouillement : Non</li>");
    let mut v = Vehicle::default();
    assert_eq!(parcora::tm_page::apply_fiche(&mut v, &html), None);
    assert_eq!(v.options.get("agenouillement").map(|s| s.as_str()), Some("Non"));
    assert_eq!(v.options.get("ufr").map(|s| s.as_str()), Some("Oui"));
}

#[test]
fn transport_manager_matches_long_fleet_labels() {
    use std::collections::HashSet;
    let existing: Vec<String> = ["344", "723", "051 e", "0103 - nuit", "12"].iter().map(|s| s.to_string()).collect();
    let incoming: HashSet<String> = ["344 fuck 636 solapisse", "723 solaris tjrs en panne", "051 e", "0103 - nuit", "123 truc"].iter().map(|s| s.to_string()).collect();
    let f = |k: &str| parcora::tm_page::find_existing(&existing, k, &incoming);
    assert_eq!(f("344 fuck 636 solapisse"), Some(0));      // « 344 » dans le logiciel, libellé long sur le site
    assert_eq!(f("723 solaris tjrs en panne"), Some(1));
    assert_eq!(f("051 e"), Some(2));                          // identique
    assert_eq!(f("0103 - nuit"), Some(3));
    assert_eq!(f("123 truc"), None);                          // « 12 » n'est pas « 123 »
    assert_eq!(f("999 x"), None);
    // « 051 e » existe déjà en entier : le site « 051 » ne doit pas le prendre
    assert_eq!(parcora::tm_page::find_existing(&existing, "051", &incoming), None);
}

#[test]
fn duplicate_vehicles_are_found_and_merged_with_their_records() {
    let dir = tempfile::tempdir().unwrap();
    let store = SpaceStore { folder: dir.path().to_path_buf() };
    let mut conn = store.open(Space::Game).unwrap();
    let mut d = SpaceData::default();
    d.vehicles.push(Vehicle { fleet_number: Some("723".into()), notes: Some("à surveiller".into()), mileage: 500_000, ..Vehicle::default() });
    d.vehicles.push(Vehicle { fleet_number: Some("723 Solaris Tjrs en panne".into()), brand: Some("Iveco".into()), model: Some("Urbanway 18".into()), mileage: 501_048, seats_sitting: Some(40),
        options: [("clim".to_string(), "Climatisation".to_string())].into_iter().collect(), ..Vehicle::default() });
    d.vehicles.push(Vehicle { fleet_number: Some("051".into()), brand: Some("Mercedes".into()), ..Vehicle::default() });
    d.vehicles.push(Vehicle { fleet_number: Some("051 E".into()), brand: Some("Iveco".into()), ..Vehicle::default() }); // autre marque : pas un doublon
    d.vehicles.push(Vehicle { fleet_number: Some("12".into()), ..Vehicle::default() });
    d.vehicles.push(Vehicle { fleet_number: Some("123".into()), ..Vehicle::default() });
    save_all(&mut conn, &mut d).unwrap();
    let (keep, other) = (d.vehicles[0].id, d.vehicles[1].id);
    assert_eq!(d.find_duplicates(), vec![(keep, other)]);
    d.fuel.push(FuelEntry { vehicle_id: other, quantity: 40.0, amount: 60.0, mileage: 501_000, ..FuelEntry::default() });
    save_all(&mut conn, &mut d).unwrap();

    assert!(d.merge_vehicles(keep, other, false));
    save_all(&mut conn, &mut d).unwrap();
    let back = load_all(&conn).unwrap();
    assert_eq!(back.vehicles.len(), 5);
    let v = back.vehicle(keep).unwrap();
    assert_eq!(v.fleet_number.as_deref(), Some("723"));
    assert_eq!((v.brand.as_deref(), v.model.as_deref(), v.mileage, v.seats_sitting), (Some("Iveco"), Some("Urbanway 18"), 501_048, Some(40)));
    assert_eq!(v.notes.as_deref(), Some("à surveiller"));
    assert_eq!(v.options.get("clim").map(|s| s.as_str()), Some("Climatisation"));
    assert_eq!(back.fuel.len(), 1, "le plein rattaché au doublon doit survivre");
    assert_eq!(back.fuel[0].vehicle_id, keep);
    assert!(back.find_duplicates().is_empty());
}
