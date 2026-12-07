//! Parcora - gestion de parc de véhicules : cœur métier (sans interface).

pub mod alerts;
pub mod attachments;
pub mod backup;
pub mod catalog;
pub mod costs;
pub mod csv_import;
pub mod db;
pub mod excel;
pub mod models;
pub mod options;
pub mod logos_data;
pub mod tm_page;
pub mod tm_browser;
pub mod personal_catalog;
pub mod pdf;
pub mod preview;
pub mod reminders;
pub mod settings;
pub mod ui;
pub mod update;

pub const VERSION: &str = env!("PARCORA_VERSION");
