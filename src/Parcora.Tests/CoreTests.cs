using Parcora.Core.Data;
using Parcora.Core.Models;
using Parcora.Core.Services;
using Xunit;

namespace Parcora.Tests;

public class CoreTests : IDisposable
{
    private readonly string _dir = Path.Combine(Path.GetTempPath(), "parcora-test-" + Guid.NewGuid());
    private readonly SpaceStore _store;
    public CoreTests() => _store = new SpaceStore(_dir);
    public void Dispose() { Microsoft.Data.Sqlite.SqliteConnection.ClearAllPools(); try { Directory.Delete(_dir, true); } catch { } }

    [Theory]
    [InlineData(-1, AlertLevel.Overdue)]
    [InlineData(0, AlertLevel.Soon)]
    [InlineData(30, AlertLevel.Soon)]
    [InlineData(31, AlertLevel.Ok)]
    public void DocumentLevel(int offset, AlertLevel expected)
    {
        var today = new DateTime(2026, 12, 2);
        Assert.Equal(expected, AlertService.LevelFor(today.AddDays(offset), today, 30));
    }

    [Fact]
    public void AlertsListDocumentsAndPlans()
    {
        var today = new DateTime(2026, 12, 2);
        using (var db = _store.Open(Space.Fleet))
        {
            var v = new Vehicle { Name = "Bus", FleetNumber = "214", Mileage = 99_500, Category = VehicleCategory.UrbanBus };
            v.Documents.Add(new VehicleDocument { Type = DocumentType.TechnicalInspection, DueDate = today.AddDays(12) });
            v.Documents.Add(new VehicleDocument { Type = DocumentType.Insurance, DueDate = today.AddDays(200) });
            v.Plans.Add(new MaintenancePlan { Task = "Vidange", EveryKm = 20_000, LastDoneKm = 80_000 });
            db.Vehicles.Add(v); db.SaveChanges();
        }
        using var db2 = _store.Open(Space.Fleet);
        var alerts = AlertService.Compute(db2, today);
        Assert.Equal(2, alerts.Count);
        Assert.Contains(alerts, a => a.What.StartsWith("Entretien") && a.Level == AlertLevel.Soon);
        Assert.Contains(alerts, a => a.What == "Contrôle technique" && a.DaysLeft == 12);
    }

    [Fact]
    public void ConsumptionAndCostPerKm()
    {
        var v = new Vehicle { Name = "X" };
        v.FuelEntries.Add(new FuelEntry { Date = new DateTime(2026, 1, 1), Quantity = 50, Amount = 80, Mileage = 1000 });
        v.FuelEntries.Add(new FuelEntry { Date = new DateTime(2026, 2, 1), Quantity = 30, Amount = 48, Mileage = 1500 });
        v.Interventions.Add(new Intervention { Date = new DateTime(2026, 1, 15), Cost = 152, Mileage = 1200 });
        var c = CostService.For(v);
        Assert.Equal(6.0, c.ConsumptionPer100!.Value, 3);
        Assert.Equal(500, c.DistanceKm);
        Assert.Equal(0.56m, c.CostPerKm);
    }

    [Fact]
    public void BackupAndRestoreRoundTrip()
    {
        using (var db = _store.Open(Space.Personal)) { db.Owners.Add(new Owner { Name = "Alice" }); db.SaveChanges(); }
        Microsoft.Data.Sqlite.SqliteConnection.ClearAllPools();
        var zip = BackupService.Backup(_store, Path.Combine(_dir, "bk"), DateTime.Now);
        using (var db = _store.Open(Space.Personal)) { db.Owners.Add(new Owner { Name = "Bob" }); db.SaveChanges(); }
        Microsoft.Data.Sqlite.SqliteConnection.ClearAllPools();
        BackupService.Restore(_store, zip);
        using var db3 = _store.Open(Space.Personal);
        Assert.Single(db3.Owners);
    }
}

public class ImportAndSettingsTests
{
    [Fact]
    public void ImportsSemicolonCsvWithAccentsAndReportsErrors()
    {
        var csv = "Nom;Marque;Modèle;Immatriculation;Année;Kilométrage;Catégorie;Énergie\n" +
                  "Bus 1;Heuliez;GX337;AB-123-CD;2019;245 000;Bus urbain;GNV\n" +
                  "\"Car, grand\";Setra;S516;EF-456-GH;abcd;10;Autocar;Diesel\n" +
                  ";;;;;;;\n";
        var r = Parcora.Core.Services.CsvImportService.ImportVehicles(csv, Parcora.Core.Models.VehicleCategory.Other);
        Assert.Equal(2, r.Vehicles.Count);
        Assert.Equal(245000, r.Vehicles[0].Mileage);
        Assert.Equal(Parcora.Core.Models.EnergyType.Cng, r.Vehicles[0].Energy);
        Assert.Equal(Parcora.Core.Models.VehicleCategory.Coach, r.Vehicles[1].Category);
        Assert.Equal("Car, grand", r.Vehicles[1].Name);
        Assert.Contains(r.Errors, e => e.Contains("année invalide"));
    }

    [Fact]
    public void SettingsRoundTripAndAutoBackupOncePerDay()
    {
        var dir = Path.Combine(Path.GetTempPath(), "parcora-set-" + Guid.NewGuid());
        var s = new Parcora.Core.Services.AppSettings { Theme = "Dark", WarnDays = 15 }; s.Save(dir);
        Assert.Equal("Dark", Parcora.Core.Services.AppSettings.Load(dir).Theme);
        var store = new Parcora.Core.Data.SpaceStore(dir);
        using (store.Open(Parcora.Core.Models.Space.Game)) { }
        Microsoft.Data.Sqlite.SqliteConnection.ClearAllPools();
        var bk = Path.Combine(dir, "bk");
        Assert.NotNull(Parcora.Core.Services.BackupService.AutoBackup(store, bk, new DateTime(2026, 12, 2, 9, 0, 0)));
        Assert.Null(Parcora.Core.Services.BackupService.AutoBackup(store, bk, new DateTime(2026, 12, 2, 18, 0, 0)));
        Directory.Delete(dir, true);
    }
}

public class CatalogTests
{
    [Fact]
    public void BrandsAndModelsDependOnCategory()
    {
        var urban = Parcora.Core.Services.VehicleCatalog.Brands(Parcora.Core.Models.VehicleCategory.UrbanBus);
        Assert.Contains("Heuliez Bus", urban); Assert.Contains("Mercedes-Benz", urban); Assert.DoesNotContain("Sunsundegui", urban);
        var coach = Parcora.Core.Services.VehicleCatalog.Brands(Parcora.Core.Models.VehicleCategory.Coach);
        Assert.Contains("Setra", coach); Assert.DoesNotContain("Heuliez Bus", coach);
        Assert.Contains("Citaro", Parcora.Core.Services.VehicleCatalog.Models(Parcora.Core.Models.VehicleCategory.UrbanBus, "mercedes-benz"));
        Assert.Contains("Tourismo", Parcora.Core.Services.VehicleCatalog.Models(Parcora.Core.Models.VehicleCategory.Coach, "Mercedes-Benz"));
        Assert.Contains("Master", Parcora.Core.Services.VehicleCatalog.Models(Parcora.Core.Models.VehicleCategory.ServiceVehicle, "Renault"));
        Assert.Empty(Parcora.Core.Services.VehicleCatalog.Models(Parcora.Core.Models.VehicleCategory.Coach, "Inconnue"));
        Assert.All(new[] { Parcora.Core.Models.VehicleCategory.UrbanBus, Parcora.Core.Models.VehicleCategory.ArticulatedBus, Parcora.Core.Models.VehicleCategory.Midibus, Parcora.Core.Models.VehicleCategory.Coach, Parcora.Core.Models.VehicleCategory.ServiceVehicle },
            c => Assert.NotEmpty(Parcora.Core.Services.VehicleCatalog.Brands(c)));
    }

    [Fact]
    public void DisplayWorksWithoutName()
    {
        var v = new Parcora.Core.Models.Vehicle { FleetNumber = "214", Brand = "Heuliez Bus", Model = "GX 337", Plate = "AB-123-CD" };
        Assert.Equal("214 - Heuliez Bus GX 337 (AB-123-CD)", v.Display);
        Assert.Equal("Véhicule 0", new Parcora.Core.Models.Vehicle().Display);
    }
}

public class UpdateTests
{
    const string Json = """
    {"tag_name":"v0.2.0","draft":false,"body":"Notes","assets":[
      {"name":"autre.zip","browser_download_url":"https://x/autre.zip"},
      {"name":"Parcora-0.2.0-win-x64.exe","browser_download_url":"https://x/Parcora-0.2.0-win-x64.exe","digest":"sha256:ABCDEF"}]}
    """;

    [Fact]
    public void ParsesLatestRelease()
    {
        var r = Parcora.Core.Services.UpdateService.ParseLatest(Json)!;
        Assert.Equal(new Version(0, 2, 0), r.Version);
        Assert.Equal("Parcora-0.2.0-win-x64.exe", r.AssetName);
        Assert.Equal("ABCDEF", r.Sha256);
        Assert.Null(Parcora.Core.Services.UpdateService.ParseLatest("""{"tag_name":"v1.0.0","assets":[]}"""));
        Assert.Null(Parcora.Core.Services.UpdateService.ParseLatest("""{"tag_name":"abc","assets":[]}"""));
    }

    [Theory]
    [InlineData("0.2.0", "0.1.1", true)]
    [InlineData("0.1.1", "0.1.1", false)]
    [InlineData("0.1.10", "0.1.9", true)]
    [InlineData("0.1.0", "0.1.1", false)]
    [InlineData("1.0.0", "0.9.9", true)]
    public void VersionComparison(string latest, string current, bool expected)
    {
        Assert.True(Parcora.Core.Services.UpdateService.TryParseVersion("v" + latest, out var l));
        Assert.True(Parcora.Core.Services.UpdateService.TryParseVersion(current, out var c));
        Assert.Equal(expected, Parcora.Core.Services.UpdateService.IsNewer(l, c));
        Assert.Equal(new Version(0, 1, 1), Parcora.Core.Services.UpdateService.Normalize(new Version(0, 1, 1, 0)));
    }

    sealed class Fake : HttpMessageHandler
    {
        public byte[] Data = System.Text.Encoding.UTF8.GetBytes("contenu de test");
        protected override Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken ct) =>
            Task.FromResult(new HttpResponseMessage(System.Net.HttpStatusCode.OK) { Content = new ByteArrayContent(Data) });
    }

    [Fact]
    public async Task DownloadVerifiesChecksum()
    {
        var fake = new Fake();
        var good = Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(fake.Data));
        var path = Path.Combine(Path.GetTempPath(), "parcora-dl-" + Guid.NewGuid() + ".exe");
        using var http = new HttpClient(fake);
        var ok = new Parcora.Core.Services.ReleaseInfo(new Version(0, 2, 0), "v0.2.0", "a-win-x64.exe", "https://x/a", good, "");
        await Parcora.Core.Services.UpdateService.DownloadAsync(http, ok, path);
        Assert.True(File.Exists(path)); File.Delete(path);
        var bad = ok with { Sha256 = "00" };
        await Assert.ThrowsAsync<InvalidDataException>(() => Parcora.Core.Services.UpdateService.DownloadAsync(http, bad, path));
        Assert.False(File.Exists(path));
    }
}
