using System.Windows;
using Microsoft.Win32;
using Parcora.Core.Models;
using Parcora.Core.Services;

namespace Parcora.App;

public partial class MainWindow : Window
{
    public MainWindow()
    {
        InitializeComponent();
        var v = System.Reflection.Assembly.GetExecutingAssembly().GetName().Version;
        if (v != null) Title += $" - v{v.Major}.{v.Minor}.{v.Build}";
        ShowHome();
    }

    public void ShowHome()
    {
        (Host.Content as IDisposable)?.Dispose();
        var home = new HomeView();
        home.OpenSpace += OpenSpace;
        Host.Content = home;
    }

    void OpenSpace(Space s)
    {
        (Host.Content as IDisposable)?.Dispose();
        var v = new SpaceView(s, App.Store, App.Settings);
        v.BackRequested += ShowHome;
        Host.Content = v;
    }

    protected override void OnClosed(EventArgs e) { (Host.Content as IDisposable)?.Dispose(); base.OnClosed(e); }

    void Theme_Click(object sender, RoutedEventArgs e)
    {
        App.Settings.Theme = App.Settings.Theme == "Dark" ? "Light" : "Dark";
        App.ApplyTheme(App.Settings.Theme); App.SaveSettings();
    }

    void Backup_Click(object sender, RoutedEventArgs e)
    {
        try
        {
            (Host.Content as SpaceView)?.Save();
            var path = BackupService.Backup(App.Store, App.BackupFolder(), DateTime.Now);
            MessageBox.Show("Sauvegarde créée :\n" + path, "Parcora", MessageBoxButton.OK, MessageBoxImage.Information);
        }
        catch (Exception ex) { MessageBox.Show("Échec de la sauvegarde : " + ex.Message, "Parcora", MessageBoxButton.OK, MessageBoxImage.Error); }
    }

    void Restore_Click(object sender, RoutedEventArgs e)
    {
        var dlg = new OpenFileDialog { Filter = "Sauvegarde Parcora (*.zip)|*.zip", InitialDirectory = App.BackupFolder() };
        if (dlg.ShowDialog() != true) return;
        if (MessageBox.Show("Les données actuelles seront remplacées par celles de la sauvegarde. Continuer ?", "Restaurer", MessageBoxButton.YesNo, MessageBoxImage.Warning) != MessageBoxResult.Yes) return;
        try
        {
            (Host.Content as IDisposable)?.Dispose();
            Microsoft.Data.Sqlite.SqliteConnection.ClearAllPools();
            BackupService.Restore(App.Store, dlg.FileName);
            ShowHome();
            MessageBox.Show("Restauration terminée.", "Parcora", MessageBoxButton.OK, MessageBoxImage.Information);
        }
        catch (Exception ex) { MessageBox.Show("Échec de la restauration : " + ex.Message, "Parcora", MessageBoxButton.OK, MessageBoxImage.Error); ShowHome(); }
    }

    void Settings_Click(object sender, RoutedEventArgs e) { new SettingsWindow { Owner = this }.ShowDialog(); (Host.Content as HomeView)?.Refresh(); }
}
