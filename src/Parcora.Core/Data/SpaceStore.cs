using Parcora.Core.Models;

namespace Parcora.Core.Data;

/// <summary>Un fichier SQLite par espace, dans le dossier de données de l'application.</summary>
public class SpaceStore
{
    public string DataFolder { get; }
    public SpaceStore(string dataFolder)
    {
        DataFolder = dataFolder;
        Directory.CreateDirectory(dataFolder);
    }

    public static string DefaultFolder() =>
        Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "Parcora");

    public string DbPath(Space s) => Path.Combine(DataFolder, s switch { Space.Game => "jeu.db", Space.Personal => "personnel.db", _ => "transport.db" });

    public ParcoraDbContext Open(Space s)
    {
        var ctx = new ParcoraDbContext($"Data Source={DbPath(s)}");
        ctx.Database.EnsureCreated();
        return ctx;
    }
}
