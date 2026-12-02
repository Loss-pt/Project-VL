//! Échéances : documents et entretiens planifiés.

use crate::models::*;
use chrono::NaiveDate;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AlertLevel { Ok, Soon, Overdue }

#[derive(Debug, Clone)]
pub struct Alert {
    pub vehicle_id: i64,
    pub vehicle_name: String,
    pub what: String,
    pub due_date: Option<NaiveDate>,
    pub due_km: Option<i64>,
    pub level: AlertLevel,
    pub days_left: Option<i64>,
}

pub fn level_for(due: NaiveDate, today: NaiveDate, warn_days: i64) -> AlertLevel {
    let days = (due - today).num_days();
    if days < 0 { AlertLevel::Overdue } else if days <= warn_days { AlertLevel::Soon } else { AlertLevel::Ok }
}

/// Échéances dépassées ou proches (documents + plans d'entretien), les plus urgentes d'abord.
pub fn compute(data: &SpaceData, today: NaiveDate, warn_days: i64, warn_km: i64) -> Vec<Alert> {
    let mut list = Vec::new();
    for d in &data.documents {
        let (Some(due), Some(v)) = (d.due_date, data.vehicle(d.vehicle_id)) else { continue };
        let level = level_for(due, today, warn_days);
        if level == AlertLevel::Ok { continue; }
        let what = match d.label.as_deref().map(str::trim).filter(|l| !l.is_empty()) {
            Some(l) => format!("{} - {}", d.doc_type.label(), l),
            None => d.doc_type.label().to_string(),
        };
        list.push(Alert { vehicle_id: v.id, vehicle_name: v.display(), what, due_date: Some(due), due_km: None, level, days_left: Some((due - today).num_days()) });
    }
    for v in &data.vehicles {
        let Some(due) = v.ct_due else { continue };
        let level = level_for(due, today, warn_days);
        if level == AlertLevel::Ok { continue; }
        list.push(Alert { vehicle_id: v.id, vehicle_name: v.display(), what: "Contrôle technique".into(), due_date: Some(due), due_km: None, level, days_left: Some((due - today).num_days()) });
    }
    for p in &data.plans {
        let Some(v) = data.vehicle(p.vehicle_id) else { continue };
        let due_date = match (p.every_days, p.last_done_date) { (Some(n), Some(d)) => Some(d + chrono::Duration::days(n)), _ => None };
        let due_km = match (p.every_km, p.last_done_km) { (Some(n), Some(k)) => Some(k + n), _ => None };
        let mut level = AlertLevel::Ok; let mut days = None;
        if let Some(d) = due_date { level = level_for(d, today, warn_days); days = Some((d - today).num_days()); }
        if let Some(k) = due_km {
            let kl = if v.mileage >= k { AlertLevel::Overdue } else if k - v.mileage <= warn_km { AlertLevel::Soon } else { AlertLevel::Ok };
            if kl > level { level = kl; }
        }
        if level == AlertLevel::Ok { continue; }
        list.push(Alert { vehicle_id: v.id, vehicle_name: v.display(), what: format!("Entretien : {}", p.task), due_date, due_km, level, days_left: days });
    }
    list.sort_by(|a, b| b.level.cmp(&a.level).then(a.days_left.unwrap_or(i64::MAX).cmp(&b.days_left.unwrap_or(i64::MAX))));
    list
}

impl Alert {
    pub fn state_text(&self) -> String {
        match (self.level, self.days_left) {
            (AlertLevel::Overdue, Some(d)) => format!("Dépassé de {} j", -d),
            (AlertLevel::Overdue, None) => "Dépassé".into(),
            (_, Some(0)) => "Aujourd'hui".into(),
            (_, Some(d)) => format!("Dans {d} j"),
            _ => "Bientôt".into(),
        }
    }
}
