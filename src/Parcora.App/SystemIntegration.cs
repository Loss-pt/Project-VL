using System.Diagnostics;
using System.IO;
using System.Reflection;
using Microsoft.Win32;
using Parcora.Core.Services;

namespace Parcora.App;

/// <summary>Démarrage automatique avec Windows et mise à jour de l'exécutable.</summary>
public static class SystemIntegration
{
    const string RunKey = @"Software\Microsoft\Windows\CurrentVersion\Run";
    const string RunName = "Parcora";

    public static Version CurrentVersion
    {
        get
        {
            var v = Assembly.GetExecutingAssembly().GetName().Version ?? new Version(0, 0, 0);
            return UpdateService.Normalize(v);
        }
    }

    public static string? ExePath => Environment.ProcessPath;

    /// <summary>Vrai seulement pour l'exécutable installé (Parcora.exe), pas pour « dotnet run ».</summary>
    public static bool IsInstalledExe => ExePath != null && Path.GetFileName(ExePath).Equals("Parcora.exe", StringComparison.OrdinalIgnoreCase);

    // ----- Démarrage avec Windows -----
    public static bool IsAutoStartEnabled()
    {
        try { using var k = Registry.CurrentUser.OpenSubKey(RunKey); return k?.GetValue(RunName) is string; }
        catch { return false; }
    }

    public static void SetAutoStart(bool enabled)
    {
        using var k = Registry.CurrentUser.OpenSubKey(RunKey, writable: true) ?? Registry.CurrentUser.CreateSubKey(RunKey);
        if (enabled)
        {
            if (!IsInstalledExe) throw new InvalidOperationException("Le démarrage automatique n'est disponible qu'avec l'exécutable Parcora.exe.");
            k.SetValue(RunName, $"\"{ExePath}\"");
        }
        else k.DeleteValue(RunName, throwOnMissingValue: false);
    }

    /// <summary>Si le programme a été déplacé, remet le bon chemin dans le démarrage automatique.</summary>
    public static void RefreshAutoStartPath()
    {
        try { if (IsInstalledExe && IsAutoStartEnabled()) SetAutoStart(true); } catch { }
    }

    // ----- Mise à jour -----
    public static async Task<ReleaseInfo?> CheckForUpdateAsync()
    {
        using var http = UpdateService.CreateClient();
        var latest = await UpdateService.GetLatestAsync(http);
        return latest != null && UpdateService.IsNewer(latest.Version, CurrentVersion) ? latest : null;
    }

    /// <summary>Télécharge la nouvelle version, puis lance un petit script qui remplace l'exécutable après la fermeture de Parcora et le relance.</summary>
    public static async Task DownloadAndRestartAsync(ReleaseInfo release, IProgress<double>? progress)
    {
        if (!IsInstalledExe) throw new InvalidOperationException("La mise à jour automatique n'est possible qu'avec l'exécutable Parcora.exe (pas en mode développement).");
        var exe = ExePath!; var dir = Path.GetDirectoryName(exe)!;
        var newExe = Path.Combine(dir, "Parcora.update.exe");
        try { File.WriteAllText(Path.Combine(dir, ".parcora-write-test"), ""); File.Delete(Path.Combine(dir, ".parcora-write-test")); }
        catch { throw new InvalidOperationException($"Impossible d'écrire dans le dossier de Parcora ({dir}). Déplacez Parcora.exe dans un dossier où vous avez les droits (Documents, Bureau…), ou téléchargez la nouvelle version à la main."); }

        using var http = UpdateService.CreateClient();
        await UpdateService.DownloadAsync(http, release, newExe, progress);

        var script = Path.Combine(Path.GetTempPath(), "parcora-update.cmd");
        File.WriteAllText(script,
$@"@echo off
set tries=0
:retry
ping -n 2 127.0.0.1 >nul
move /y ""{newExe}"" ""{exe}"" >nul 2>&1
if errorlevel 1 (
  set /a tries+=1
  if %tries% lss 30 goto retry
  exit /b 1
)
start """" ""{exe}""
(goto) 2>nul & del ""%~f0""
");
        Process.Start(new ProcessStartInfo("cmd.exe", $"/c \"{script}\"") { CreateNoWindow = true, UseShellExecute = false });
        System.Windows.Application.Current.Shutdown();
    }
}
