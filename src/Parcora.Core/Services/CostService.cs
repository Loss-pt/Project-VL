using Parcora.Core.Models;

namespace Parcora.Core.Services;

public record VehicleCosts(decimal Fuel, decimal Maintenance, int DistanceKm, double? ConsumptionPer100, decimal? CostPerKm);

public static class CostService
{
    /// <summary>Consommation moyenne aux 100 km : pleins complets uniquement, entre le premier et le dernier relevé.</summary>
    public static double? Consumption(IEnumerable<FuelEntry> entries)
    {
        var e = entries.Where(x => x.FullTank).OrderBy(x => x.Mileage).ToList();
        if (e.Count < 2) return null;
        var km = e[^1].Mileage - e[0].Mileage;
        if (km <= 0) return null;
        var qty = e.Skip(1).Sum(x => x.Quantity);
        return qty / km * 100.0;
    }

    public static VehicleCosts For(Vehicle v, DateTime? from = null, DateTime? to = null)
    {
        bool In(DateTime d) => (from == null || d >= from) && (to == null || d <= to);
        var fuel = v.FuelEntries.Where(f => In(f.Date)).ToList();
        var inter = v.Interventions.Where(i => In(i.Date)).ToList();
        var fuelCost = fuel.Sum(f => f.Amount);
        var maint = inter.Sum(i => i.Cost);
        var allKm = fuel.Select(f => f.Mileage).Concat(inter.Where(i => i.Mileage.HasValue).Select(i => i.Mileage!.Value)).ToList();
        var dist = allKm.Count >= 2 ? allKm.Max() - allKm.Min() : 0;
        decimal? perKm = dist > 0 ? (fuelCost + maint) / dist : null;
        return new VehicleCosts(fuelCost, maint, dist, Consumption(fuel), perKm);
    }
}
