using System.Globalization;
using System.Windows;
using System.Windows.Markup;
using Parcora.Core.Data;
using Parcora.Core.Services;

namespace Parcora.App;

public partial class App : Application
{
    public static SpaceStore Store { get; private set; } = null!;
    public static AppSettings Settings { get; private set; } = new();

    protected override void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);
        var fr = new CultureInfo("fr-FR");
        CultureInfo.DefaultThreadCurrentCulture = fr; CultureInfo.DefaultThreadCurrentUICulture = fr;
        Thread.CurrentThread.CurrentCulture = fr; Thread.CurrentThread.CurrentUICulture = fr;
        FrameworkElement.LanguageProperty.OverrideMetadata(typeof(FrameworkElement), new FrameworkPropertyMetadata(XmlLanguage.GetLanguage(fr.IetfLanguageTag)));

        DispatcherUnhandledException += (_, ex) =>
        {
            MessageBox.Show("Une erreur est survenue :\n" + ex.Exception.Message, "Parcora", MessageBoxButton.OK, MessageBoxImage.Error);
            ex.Handled = true;
        };

        var folder = SpaceStore.DefaultFolder();
        Store = new SpaceStore(folder);
        Settings = AppSettings.Load(folder);
        ApplyTheme(Settings.Theme);
        try { if (Settings.AutoBackup) BackupService.AutoBackup(Store, BackupFolder(), DateTime.Now); } catch { /* la sauvegarde ne doit jamais bloquer le démarrage */ }

        var main = new MainWindow();
        main.Show();
        SystemIntegration.RefreshAutoStartPath();
        if (Settings.CheckUpdatesAtStartup && SystemIntegration.IsInstalledExe) _ = StartupUpdateCheckAsync(main);
    }

    static async Task StartupUpdateCheckAsync(Window owner)
    {
        try
        {
            var found = await SystemIntegration.CheckForUpdateAsync();
            if (found == null) return;
            if (!Settings.AutoInstallUpdates &&
                MessageBox.Show(owner, $"La version {found.Version} de Parcora est disponible (vous avez la {SystemIntegration.CurrentVersion}).\n\nInstaller maintenant ? Parcora redémarrera, vos données sont conservées.",
                    "Mise à jour disponible", MessageBoxButton.YesNo, MessageBoxImage.Information) != MessageBoxResult.Yes) return;
            await SystemIntegration.DownloadAndRestartAsync(found, null);
        }
        catch { /* pas de connexion ou dossier non modifiable : on réessaiera au prochain démarrage */ }
    }

    public static string BackupFolder() => string.IsNullOrWhiteSpace(Settings.BackupFolder) ? System.IO.Path.Combine(Store.DataFolder, "sauvegardes") : Settings.BackupFolder!;

    public static void ApplyTheme(string theme)
    {
        var dict = new ResourceDictionary { Source = new Uri($"Themes/{(theme == "Dark" ? "Dark" : "Light")}.xaml", UriKind.Relative) };
        var md = Current.Resources.MergedDictionaries;
        md.Clear(); md.Add(dict);
    }

    public static void SaveSettings() => Settings.Save(Store.DataFolder);
}
