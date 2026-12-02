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

        new MainWindow().Show();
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
