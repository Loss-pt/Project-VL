using System.Text.Json;

namespace Parcora.Core.Services;

public class AppSettings
{
    public string Theme { get; set; } = "Light";          // Light | Dark
    public int WarnDays { get; set; } = 30;
    public int WarnKm { get; set; } = 1000;
    public bool AutoBackup { get; set; } = true;
    public string? BackupFolder { get; set; }
    public bool StartWithWindows { get; set; }
    public bool CheckUpdatesAtStartup { get; set; } = true;
    public bool AutoInstallUpdates { get; set; }

    public static string PathFor(string folder) => Path.Combine(folder, "parametres.json");

    public static AppSettings Load(string folder)
    {
        try { return JsonSerializer.Deserialize<AppSettings>(File.ReadAllText(PathFor(folder))) ?? new(); }
        catch { return new(); }
    }

    public void Save(string folder)
    {
        Directory.CreateDirectory(folder);
        File.WriteAllText(PathFor(folder), JsonSerializer.Serialize(this, new JsonSerializerOptions { WriteIndented = true }));
    }
}
