using System.Windows;
using System.Windows.Controls;
using Parcora.Core.Services;

namespace Parcora.App;

public sealed class SettingsWindow : Window
{
    readonly TextBox _days = new() { Width = 80 }, _km = new() { Width = 80 }, _folder = new() { Width = 360 };
    readonly CheckBox _auto = new() { Content = "Sauvegarde automatique (une par jour, 10 conservées)" };
    readonly CheckBox _startup = new() { Content = "Lancer Parcora au démarrage de Windows" };
    readonly CheckBox _checkUpdates = new() { Content = "Rechercher les mises à jour au démarrage de Parcora" };
    readonly CheckBox _autoInstall = new() { Content = "Installer automatiquement les mises à jour (sans demander)" };
    readonly TextBlock _updateStatus = new() { TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 8, 0, 4) };
    readonly ProgressBar _progress = new() { Height = 8, Minimum = 0, Maximum = 1, Visibility = Visibility.Collapsed, Margin = new Thickness(0, 4, 0, 4) };
    readonly Button _check = new() { Content = "Rechercher les mises à jour", Style = (Style)Application.Current.Resources["GhostButton"] };
    readonly Button _install = new() { Content = "Installer la mise à jour", Style = (Style)Application.Current.Resources["PrimaryButton"], Visibility = Visibility.Collapsed };
    ReleaseInfo? _found;

    public SettingsWindow()
    {
        SetResourceReference(BackgroundProperty, "Bg"); FontFamily = new System.Windows.Media.FontFamily("Segoe UI");
        Title = "Paramètres"; Width = 600; SizeToContent = SizeToContent.Height; ResizeMode = ResizeMode.NoResize; WindowStartupLocation = WindowStartupLocation.CenterOwner;
        var s = App.Settings;
        _days.Text = s.WarnDays.ToString(); _km.Text = s.WarnKm.ToString(); _folder.Text = App.BackupFolder(); _auto.IsChecked = s.AutoBackup;
        _startup.IsChecked = SystemIntegration.IsAutoStartEnabled(); _checkUpdates.IsChecked = s.CheckUpdatesAtStartup; _autoInstall.IsChecked = s.AutoInstallUpdates;

        var sp = new StackPanel { Margin = new Thickness(20) };
        sp.Children.Add(Section("Alertes"));
        sp.Children.Add(Row("Alerte avant échéance (jours)", _days));
        sp.Children.Add(Row("Alerte avant entretien (km)", _km));
        sp.Children.Add(Section("Sauvegardes"));
        sp.Children.Add(Row("Dossier de sauvegarde", _folder));
        _auto.Margin = new Thickness(0, 0, 0, 6); sp.Children.Add(_auto);
        sp.Children.Add(new TextBlock { Text = "Données : " + App.Store.DataFolder, Opacity = 0.7, Margin = new Thickness(0, 0, 0, 6), TextWrapping = TextWrapping.Wrap });

        sp.Children.Add(Section("Démarrage"));
        sp.Children.Add(_startup);

        sp.Children.Add(Section("Mises à jour"));
        sp.Children.Add(new TextBlock { Text = $"Version installée : {SystemIntegration.CurrentVersion}", FontWeight = FontWeights.SemiBold });
        _checkUpdates.Margin = new Thickness(0, 6, 0, 4); _autoInstall.Margin = new Thickness(0, 0, 0, 6);
        sp.Children.Add(_checkUpdates); sp.Children.Add(_autoInstall);
        var btns = new StackPanel { Orientation = Orientation.Horizontal }; btns.Children.Add(_check); btns.Children.Add(_install);
        sp.Children.Add(btns); sp.Children.Add(_progress); sp.Children.Add(_updateStatus);
        if (!SystemIntegration.IsInstalledExe)
            _updateStatus.Text = "Mode développement : la mise à jour et le démarrage automatiques ne fonctionnent qu'avec Parcora.exe.";
        _check.Click += async (_, _) => await CheckAsync();
        _install.Click += async (_, _) => await InstallAsync();

        var ok = new Button { Content = "Enregistrer", Style = (Style)Application.Current.Resources["PrimaryButton"], HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(0, 14, 0, 0) };
        ok.Click += (_, _) => SaveAndClose();
        sp.Children.Add(ok); Content = new ScrollViewer { Content = sp, VerticalScrollBarVisibility = ScrollBarVisibility.Auto };
        MaxHeight = SystemParameters.WorkArea.Height - 40;
    }

    void SaveAndClose()
    {
        var s = App.Settings;
        if (!int.TryParse(_days.Text, out var d) || d < 0 || !int.TryParse(_km.Text, out var k) || k < 0)
        { MessageBox.Show("Les délais doivent être des nombres positifs.", "Paramètres"); return; }
        try { if (_startup.IsChecked != SystemIntegration.IsAutoStartEnabled()) SystemIntegration.SetAutoStart(_startup.IsChecked == true); }
        catch (Exception ex) { MessageBox.Show(ex.Message, "Démarrage automatique"); _startup.IsChecked = SystemIntegration.IsAutoStartEnabled(); return; }
        s.WarnDays = d; s.WarnKm = k; s.AutoBackup = _auto.IsChecked == true; s.BackupFolder = _folder.Text.Trim();
        s.StartWithWindows = _startup.IsChecked == true; s.CheckUpdatesAtStartup = _checkUpdates.IsChecked == true; s.AutoInstallUpdates = _autoInstall.IsChecked == true;
        App.SaveSettings(); DialogResult = true;
    }

    async Task CheckAsync()
    {
        _check.IsEnabled = false; _install.Visibility = Visibility.Collapsed; _updateStatus.Text = "Recherche en cours…";
        try
        {
            _found = await SystemIntegration.CheckForUpdateAsync();
            if (_found == null) _updateStatus.Text = "Vous avez la dernière version.";
            else
            {
                _updateStatus.Text = $"Nouvelle version disponible : {_found.Version} (vous avez {SystemIntegration.CurrentVersion}).";
                _install.Visibility = SystemIntegration.IsInstalledExe ? Visibility.Visible : Visibility.Collapsed;
                if (!SystemIntegration.IsInstalledExe) _updateStatus.Text += " Installation automatique indisponible en mode développement.";
            }
        }
        catch (Exception ex) { _updateStatus.Text = "Impossible de vérifier les mises à jour (connexion internet ?) : " + ex.Message; }
        finally { _check.IsEnabled = true; }
    }

    async Task InstallAsync()
    {
        if (_found == null) return;
        if (MessageBox.Show("Parcora va télécharger la version " + _found.Version + ", se fermer puis redémarrer. Vos données sont conservées.\n\nContinuer ?", "Mise à jour", MessageBoxButton.YesNo, MessageBoxImage.Question) != MessageBoxResult.Yes) return;
        _install.IsEnabled = _check.IsEnabled = false; _progress.Visibility = Visibility.Visible; _updateStatus.Text = "Téléchargement…";
        try { await SystemIntegration.DownloadAndRestartAsync(_found, new Progress<double>(p => _progress.Value = p)); }
        catch (Exception ex) { _updateStatus.Text = "Échec de la mise à jour : " + ex.Message; _install.IsEnabled = _check.IsEnabled = true; _progress.Visibility = Visibility.Collapsed; }
    }

    static TextBlock Section(string t) => new() { Text = t, FontSize = 16, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 12, 0, 6), Foreground = (System.Windows.Media.Brush)Application.Current.Resources["Secondary"] };

    static FrameworkElement Row(string label, FrameworkElement input)
    {
        var d = new DockPanel { Margin = new Thickness(0, 0, 0, 8) };
        d.Children.Add(new TextBlock { Text = label, Width = 200, VerticalAlignment = VerticalAlignment.Center });
        d.Children.Add(input); return d;
    }
}
