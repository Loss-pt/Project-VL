using System.Security.Cryptography;
using System.Text.Json;

namespace Parcora.Core.Services;

public record ReleaseInfo(Version Version, string Tag, string AssetName, string DownloadUrl, string? Sha256, string Notes);

/// <summary>Recherche et téléchargement des mises à jour publiées dans les releases GitHub.</summary>
public static class UpdateService
{
    public const string Repo = "Loss-pt/Project-VL";

    public static Version Normalize(Version v) => new(v.Major, v.Minor, Math.Max(v.Build, 0));

    public static bool TryParseVersion(string? s, out Version version)
    {
        version = new Version(0, 0, 0);
        if (string.IsNullOrWhiteSpace(s)) return false;
        s = s.Trim().TrimStart('v', 'V');
        var dash = s.IndexOfAny(new[] { '-', '+' }); if (dash >= 0) s = s[..dash];
        if (!Version.TryParse(s, out var v)) return false;
        version = Normalize(v); return true;
    }

    public static bool IsNewer(Version latest, Version current) => Normalize(latest) > Normalize(current);

    /// <summary>Lit la réponse de l'API « releases/latest » et retient l'exécutable Windows.</summary>
    public static ReleaseInfo? ParseLatest(string json)
    {
        using var doc = JsonDocument.Parse(json);
        var root = doc.RootElement;
        if (root.TryGetProperty("draft", out var d) && d.ValueKind == JsonValueKind.True) return null;
        if (!root.TryGetProperty("tag_name", out var tagEl) || !TryParseVersion(tagEl.GetString(), out var ver)) return null;
        if (!root.TryGetProperty("assets", out var assets)) return null;
        foreach (var a in assets.EnumerateArray())
        {
            var name = a.TryGetProperty("name", out var n) ? n.GetString() ?? "" : "";
            if (!name.EndsWith("win-x64.exe", StringComparison.OrdinalIgnoreCase)) continue;
            var url = a.TryGetProperty("browser_download_url", out var u) ? u.GetString() : null;
            if (string.IsNullOrEmpty(url)) continue;
            string? sha = null;
            if (a.TryGetProperty("digest", out var dg) && dg.ValueKind == JsonValueKind.String)
            {
                var s = dg.GetString()!; if (s.StartsWith("sha256:", StringComparison.OrdinalIgnoreCase)) sha = s[7..];
            }
            var notes = root.TryGetProperty("body", out var b) ? b.GetString() ?? "" : "";
            return new ReleaseInfo(ver, tagEl.GetString()!, name, url!, sha, notes);
        }
        return null;
    }

    public static HttpClient CreateClient()
    {
        var http = new HttpClient { Timeout = TimeSpan.FromMinutes(5) };
        http.DefaultRequestHeaders.UserAgent.ParseAdd("Parcora-Updater");
        http.DefaultRequestHeaders.Accept.ParseAdd("application/vnd.github+json");
        return http;
    }

    public static async Task<ReleaseInfo?> GetLatestAsync(HttpClient http, string repo = Repo, CancellationToken ct = default)
    {
        var json = await http.GetStringAsync($"https://api.github.com/repos/{repo}/releases/latest", ct);
        return ParseLatest(json);
    }

    public static async Task DownloadAsync(HttpClient http, ReleaseInfo release, string targetPath, IProgress<double>? progress = null, CancellationToken ct = default)
    {
        using var resp = await http.GetAsync(release.DownloadUrl, HttpCompletionOption.ResponseHeadersRead, ct);
        resp.EnsureSuccessStatusCode();
        var total = resp.Content.Headers.ContentLength;
        try
        {
            await using (var src = await resp.Content.ReadAsStreamAsync(ct))
            await using (var dst = new FileStream(targetPath, FileMode.Create, FileAccess.Write, FileShare.None))
            {
                var buf = new byte[81920]; long done = 0; int n;
                while ((n = await src.ReadAsync(buf, ct)) > 0)
                {
                    await dst.WriteAsync(buf.AsMemory(0, n), ct); done += n;
                    if (total > 0) progress?.Report((double)done / total.Value);
                }
            }
            if (release.Sha256 != null)
            {
                await using var fs = File.OpenRead(targetPath);
                var hash = Convert.ToHexString(await SHA256.HashDataAsync(fs, ct));
                if (!hash.Equals(release.Sha256, StringComparison.OrdinalIgnoreCase))
                    throw new InvalidDataException("Le fichier téléchargé est corrompu (somme de contrôle différente).");
            }
        }
        catch { try { File.Delete(targetPath); } catch { } throw; }
    }
}
