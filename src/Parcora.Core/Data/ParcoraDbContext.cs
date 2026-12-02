using Microsoft.EntityFrameworkCore;
using Parcora.Core.Models;

namespace Parcora.Core.Data;

public class ParcoraDbContext : DbContext
{
    private readonly string _connectionString;
    public ParcoraDbContext(string connectionString) => _connectionString = connectionString;

    public DbSet<Vehicle> Vehicles => Set<Vehicle>();
    public DbSet<Owner> Owners => Set<Owner>();
    public DbSet<VehicleDocument> Documents => Set<VehicleDocument>();
    public DbSet<Intervention> Interventions => Set<Intervention>();
    public DbSet<MaintenancePlan> Plans => Set<MaintenancePlan>();
    public DbSet<FuelEntry> FuelEntries => Set<FuelEntry>();
    public DbSet<Breakdown> Breakdowns => Set<Breakdown>();

    protected override void OnConfiguring(DbContextOptionsBuilder options) => options.UseSqlite(_connectionString);

    protected override void OnModelCreating(ModelBuilder b)
    {
        b.Entity<Vehicle>().Ignore(v => v.Display);
        b.Entity<Vehicle>().Property(v => v.PurchasePrice).HasConversion<double?>();
        b.Entity<VehicleDocument>().HasOne(d => d.Vehicle).WithMany(v => v.Documents).HasForeignKey(d => d.VehicleId).OnDelete(DeleteBehavior.Cascade);
        b.Entity<Intervention>().HasOne(d => d.Vehicle).WithMany(v => v.Interventions).HasForeignKey(d => d.VehicleId).OnDelete(DeleteBehavior.Cascade);
        b.Entity<MaintenancePlan>().HasOne(d => d.Vehicle).WithMany(v => v.Plans).HasForeignKey(d => d.VehicleId).OnDelete(DeleteBehavior.Cascade);
        b.Entity<FuelEntry>().HasOne(d => d.Vehicle).WithMany(v => v.FuelEntries).HasForeignKey(d => d.VehicleId).OnDelete(DeleteBehavior.Cascade);
        b.Entity<Breakdown>().HasOne(d => d.Vehicle).WithMany(v => v.Breakdowns).HasForeignKey(d => d.VehicleId).OnDelete(DeleteBehavior.Cascade);
        b.Entity<Vehicle>().HasOne(v => v.Owner).WithMany().HasForeignKey(v => v.OwnerId).OnDelete(DeleteBehavior.SetNull);
        b.Entity<Intervention>().Property(i => i.Cost).HasConversion<double>();
        b.Entity<FuelEntry>().Property(f => f.Amount).HasConversion<double>();
    }
}
