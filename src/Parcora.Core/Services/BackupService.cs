using Parcora.Core.Data;
using Parcora.Core.Models;
using System.IO.Compression;

namespace Parcora.Core.Services;

public static class BackupService
{
    /// <summary>Crée une archive zip contenant les trois bases (si elles existent).</summary>
    public static string Backup(SpaceStore store, string targetFolder, DateTime now)
    {
        Directory.CreateDirectory(targetFolder);
        var path = Path.Combine(targetFolder, $"parcora-sauvegarde-{now:yyyyMMdd-HHmmss}.zip");
        using var zip = ZipFile.Open(path, ZipArchiveMode.Create);
        foreach (Space s in Enum.GetValues<Space>())
        {
            var db = store.DbPath(s);
            if (!File.Exists(db)) continue;
            // copie de lecture partagée pour éviter le verrou SQLite
            using var fs = new FileStream(db, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
            var entry = zip.CreateEntry(Path.GetFileName(db));
            using var es = entry.Open();
            fs.CopyTo(es);
        }
        return path;
    }

    /// <summary>Sauvegarde automatique : au plus une par jour, en conservant les <paramref name="keep"/> dernières.</summary>
    public static string? AutoBackup(SpaceStore store, string folder, DateTime now, int keep = 10)
    {
        Directory.CreateDirectory(folder);
        var prefix = $"parcora-sauvegarde-{now:yyyyMMdd}-";
        if (Directory.GetFiles(folder, prefix + "*.zip").Length > 0) return null;
        var path = Backup(store, folder, now);
        foreach (var old in Directory.GetFiles(folder, "parcora-sauvegarde-*.zip").OrderByDescending(x => x).Skip(keep))
            File.Delete(old);
        return path;
    }

    public static void Restore(SpaceStore store, string zipPath)
    {
        using var zip = ZipFile.OpenRead(zipPath);
        foreach (var e in zip.Entries)
        {
            var name = Path.GetFileName(e.FullName);
            if (name is not ("jeu.db" or "personnel.db" or "transport.db")) continue;
            e.ExtractToFile(Path.Combine(store.DataFolder, name), overwrite: true);
        }
    }
}
