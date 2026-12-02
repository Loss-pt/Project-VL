using Microsoft.EntityFrameworkCore;
using Parcora.Core.Data;
using Parcora.Core.Models;

namespace Parcora.Core.Services;

public enum AlertLevel { Ok, Soon, Overdue }

public record Alert(int VehicleId, string VehicleName, string What, DateTime? DueDate, int? DueKm, AlertLevel Level, int? DaysLeft);

public static class AlertService
{
    public static AlertLevel LevelFor(DateTime due, DateTime today, int warnDays)
    {
        var days = (due.Date - today.Date).Days;
        return days < 0 ? AlertLevel.Overdue : days <= warnDays ? AlertLevel.Soon : AlertLevel.Ok;
    }

    /// <summary>Échéances documents + entretiens planifiés, uniquement les dépassées ou proches.</summary>
    public static List<Alert> Compute(ParcoraDbContext db, DateTime today, int warnDays = 30, int warnKm = 1000)
    {
        var list = new List<Alert>();
        foreach (var d in db.Documents.Include(x => x.Vehicle).Where(x => x.DueDate != null).AsEnumerable())
        {
            var lvl = LevelFor(d.DueDate!.Value, today, warnDays);
            if (lvl == AlertLevel.Ok) continue;
            var what = d.Type.Fr() + (string.IsNullOrWhiteSpace(d.Label) ? "" : " - " + d.Label);
            list.Add(new Alert(d.VehicleId, d.Vehicle!.Display, what, d.DueDate, null, lvl, (d.DueDate!.Value.Date - today.Date).Days));
        }
        foreach (var p in db.Plans.Include(x => x.Vehicle).AsEnumerable())
        {
            var v = p.Vehicle!;
            DateTime? dueDate = p.EveryDays.HasValue && p.LastDoneDate.HasValue ? p.LastDoneDate.Value.AddDays(p.EveryDays.Value) : null;
            int? dueKm = p.EveryKm.HasValue && p.LastDoneKm.HasValue ? p.LastDoneKm.Value + p.EveryKm.Value : null;
            var lvl = AlertLevel.Ok; int? days = null;
            if (dueDate.HasValue) { lvl = LevelFor(dueDate.Value, today, warnDays); days = (dueDate.Value.Date - today.Date).Days; }
            if (dueKm.HasValue)
            {
                var kmLvl = v.Mileage >= dueKm ? AlertLevel.Overdue : dueKm - v.Mileage <= warnKm ? AlertLevel.Soon : AlertLevel.Ok;
                if (kmLvl > lvl) lvl = kmLvl;
            }
            if (lvl == AlertLevel.Ok) continue;
            list.Add(new Alert(v.Id, v.Display, "Entretien : " + p.Task, dueDate, dueKm, lvl, days));
        }
        return list.OrderByDescending(a => a.Level).ThenBy(a => a.DaysLeft ?? int.MaxValue).ToList();
    }
}
