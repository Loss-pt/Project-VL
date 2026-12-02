//! Parcora - gestion de parc de véhicules : cœur métier (sans interface).

pub mod alerts;
pub mod backup;
pub mod catalog;
pub mod costs;
pub mod csv_import;
pub mod db;
pub mod models;
pub mod settings;
pub mod ui;
pub mod update;

pub const VERSION: &str = env!("PARCORA_VERSION");
