//! Consommation et coûts par véhicule.

use crate::models::*;
use chrono::NaiveDate;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VehicleCosts {
    pub fuel: f64,
    pub maintenance: f64,
    pub distance_km: i64,
    pub consumption_per_100: Option<f64>,
    pub cost_per_km: Option<f64>,
}

/// Consommation moyenne aux 100 km : pleins complets uniquement, entre le premier et le dernier relevé.
pub fn consumption(entries: &[&FuelEntry]) -> Option<f64> {
    let mut e: Vec<&&FuelEntry> = entries.iter().filter(|x| x.full_tank).collect();
    e.sort_by_key(|x| x.mileage);
    if e.len() < 2 { return None; }
    let km = e[e.len() - 1].mileage - e[0].mileage;
    if km <= 0 { return None; }
    let qty: f64 = e.iter().skip(1).map(|x| x.quantity).sum();
    Some(qty / km as f64 * 100.0)
}

pub fn for_vehicle(data: &SpaceData, vehicle_id: i64, from: Option<NaiveDate>, to: Option<NaiveDate>) -> VehicleCosts {
    let inr = |d: NaiveDate| from.map_or(true, |f| d >= f) && to.map_or(true, |t| d <= t);
    let fuel: Vec<&FuelEntry> = data.fuel.iter().filter(|f| f.vehicle_id == vehicle_id && inr(f.date)).collect();
    let inter: Vec<&Intervention> = data.interventions.iter().filter(|i| i.vehicle_id == vehicle_id && inr(i.date)).collect();
    // plans d'entretien réalisés (espace Véhicules personnels) : leur coût compte comme de l'entretien
    let done: Vec<&MaintenancePlan> = data.plans.iter().filter(|p| p.vehicle_id == vehicle_id && p.cost.is_some() && match p.last_done_date { Some(d) => inr(d), None => from.is_none() && to.is_none() }).collect();
    let fuel_cost: f64 = fuel.iter().map(|f| f.amount).sum::<f64>() + 0.0;
    let maint: f64 = inter.iter().map(|i| i.cost).sum::<f64>() + done.iter().map(|p| p.cost.unwrap_or(0.0)).sum::<f64>() + 0.0;
    let kms: Vec<i64> = fuel.iter().map(|f| f.mileage).chain(inter.iter().filter_map(|i| i.mileage)).chain(done.iter().filter_map(|p| p.last_done_km)).collect();
    let dist = if kms.len() >= 2 { kms.iter().max().unwrap() - kms.iter().min().unwrap() } else { 0 };
    VehicleCosts {
        fuel: fuel_cost, maintenance: maint, distance_km: dist,
        consumption_per_100: consumption(&fuel),
        cost_per_km: if dist > 0 { Some((fuel_cost + maint) / dist as f64) } else { None },
    }
}
