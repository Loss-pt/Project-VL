namespace Parcora.Core.Models;

public enum Space { Game, Personal, Fleet }

public enum VehicleStatus { InService, Immobilised, ForSale, Retired }

public enum VehicleCategory { Car, Motorcycle, Van, UrbanBus, ArticulatedBus, Midibus, Coach, ServiceVehicle, Other }

public enum EnergyType { Diesel, Petrol, Cng, Hybrid, Electric, Hydrogen }

public enum DocumentType { RegistrationCard, Insurance, TechnicalInspection, Tachograph, RegulatoryCheck, Extinguisher, Other }

public enum InterventionType { Preventive, Corrective, Accident, Inspection }

public enum BreakdownStatus { Open, InProgress, Resolved }

public static class Labels
{
    public static string Fr(this Space v) => v switch { Space.Game => "Transport Manager", Space.Personal => "Véhicules personnels", _ => "Transport de voyageurs" };
    public static string Fr(this VehicleStatus v) => v switch { VehicleStatus.InService => "En service", VehicleStatus.Immobilised => "Immobilisé", VehicleStatus.ForSale => "En vente", _ => "Réformé" };
    public static string Fr(this VehicleCategory v) => v switch
    {
        VehicleCategory.Car => "Voiture", VehicleCategory.Motorcycle => "Moto", VehicleCategory.Van => "Utilitaire",
        VehicleCategory.UrbanBus => "Bus urbain", VehicleCategory.ArticulatedBus => "Bus articulé", VehicleCategory.Midibus => "Midibus",
        VehicleCategory.Coach => "Autocar", VehicleCategory.ServiceVehicle => "Véhicule de service", _ => "Autre"
    };
    public static string Fr(this EnergyType v) => v switch { EnergyType.Diesel => "Diesel", EnergyType.Petrol => "Essence", EnergyType.Cng => "GNV", EnergyType.Hybrid => "Hybride", EnergyType.Electric => "Électrique", _ => "Hydrogène" };
    public static string Fr(this DocumentType v) => v switch
    {
        DocumentType.RegistrationCard => "Carte grise", DocumentType.Insurance => "Assurance", DocumentType.TechnicalInspection => "Contrôle technique",
        DocumentType.Tachograph => "Tachygraphe", DocumentType.RegulatoryCheck => "Visite réglementaire", DocumentType.Extinguisher => "Extincteurs", _ => "Autre"
    };
    public static string Fr(this InterventionType v) => v switch { InterventionType.Preventive => "Préventif", InterventionType.Corrective => "Correctif", InterventionType.Accident => "Accident", _ => "Contrôle" };
    public static string Fr(this BreakdownStatus v) => v switch { BreakdownStatus.Open => "Ouverte", BreakdownStatus.InProgress => "En cours", _ => "Résolue" };
}
