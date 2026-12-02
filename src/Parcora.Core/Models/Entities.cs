namespace Parcora.Core.Models;

public class Owner
{
    public int Id { get; set; }
    public string Name { get; set; } = "";
    public string? Contact { get; set; }
    public override string ToString() => Name;
}

public class Vehicle
{
    public int Id { get; set; }
    public string Name { get; set; } = "";
    public string? FleetNumber { get; set; }
    public string? Brand { get; set; }
    public string? Model { get; set; }
    public string? Plate { get; set; }
    public string? Vin { get; set; }
    public int? Year { get; set; }
    public int Mileage { get; set; }
    public VehicleCategory Category { get; set; } = VehicleCategory.Car;
    public EnergyType Energy { get; set; } = EnergyType.Diesel;
    public VehicleStatus Status { get; set; } = VehicleStatus.InService;
    public int? SeatsSitting { get; set; }
    public int? SeatsStanding { get; set; }
    public string? EuroNorm { get; set; }
    public string? Notes { get; set; }

    // Transport Manager (jeu)
    public decimal? PurchasePrice { get; set; }
    public DateTime? PurchaseDate { get; set; }
    public int? Wear { get; set; }       // 0-100 %
    public int? Comfort { get; set; }    // 0-100 %

    // Véhicules personnels
    public int? OwnerId { get; set; }
    public Owner? Owner { get; set; }

    public List<VehicleDocument> Documents { get; set; } = new();
    public List<Intervention> Interventions { get; set; } = new();
    public List<MaintenancePlan> Plans { get; set; } = new();
    public List<FuelEntry> FuelEntries { get; set; } = new();
    public List<Breakdown> Breakdowns { get; set; } = new();

    /// <summary>Libellé lisible : n° de parc, nom (ou marque + modèle), immatriculation.</summary>
    public string Display
    {
        get
        {
            var label = !string.IsNullOrWhiteSpace(Name) ? Name.Trim() : string.Join(" ", new[] { Brand, Model }.Where(x => !string.IsNullOrWhiteSpace(x))).Trim();
            if (label.Length == 0) label = !string.IsNullOrWhiteSpace(Plate) ? Plate!.Trim() : $"Véhicule {Id}";
            else if (!string.IsNullOrWhiteSpace(Plate) && !label.Equals(Plate.Trim(), StringComparison.OrdinalIgnoreCase)) label += $" ({Plate.Trim()})";
            return string.IsNullOrWhiteSpace(FleetNumber) ? label : $"{FleetNumber.Trim()} - {label}";
        }
    }
}

public class VehicleDocument
{
    public int Id { get; set; }
    public int VehicleId { get; set; }
    public Vehicle? Vehicle { get; set; }
    public DocumentType Type { get; set; }
    public string? Label { get; set; }
    public DateTime? DueDate { get; set; }
    public string? FilePath { get; set; }
}

public class Intervention
{
    public int Id { get; set; }
    public int VehicleId { get; set; }
    public Vehicle? Vehicle { get; set; }
    public DateTime Date { get; set; } = DateTime.Today;
    public InterventionType Type { get; set; }
    public string Description { get; set; } = "";
    public string? Workshop { get; set; }
    public decimal Cost { get; set; }
    public int? Mileage { get; set; }
    public int DowntimeDays { get; set; }
}

public class MaintenancePlan
{
    public int Id { get; set; }
    public int VehicleId { get; set; }
    public Vehicle? Vehicle { get; set; }
    public string Task { get; set; } = "";
    public int? EveryKm { get; set; }
    public int? EveryDays { get; set; }
    public DateTime? LastDoneDate { get; set; }
    public int? LastDoneKm { get; set; }
}

public class FuelEntry
{
    public int Id { get; set; }
    public int VehicleId { get; set; }
    public Vehicle? Vehicle { get; set; }
    public DateTime Date { get; set; } = DateTime.Today;
    public double Quantity { get; set; }       // L, kWh ou kg
    public decimal Amount { get; set; }
    public int Mileage { get; set; }
    public bool FullTank { get; set; } = true;
}

public class Breakdown
{
    public int Id { get; set; }
    public int VehicleId { get; set; }
    public Vehicle? Vehicle { get; set; }
    public DateTime Date { get; set; } = DateTime.Today;
    public string Description { get; set; } = "";
    public BreakdownStatus Status { get; set; } = BreakdownStatus.Open;
    public DateTime? ResolvedDate { get; set; }
}
