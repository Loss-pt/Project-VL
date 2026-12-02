using System.Windows;
using System.Windows.Controls;

namespace Parcora.App;

public sealed class SettingsWindow : Window
{
    readonly TextBox _days = new() { Width = 80 }, _km = new() { Width = 80 }, _folder = new() { Width = 360 };
    readonly CheckBox _auto = new() { Content = "Sauvegarde automatique (une par jour, 10 conservées)" };

    public SettingsWindow()
    {
        SetResourceReference(BackgroundProperty, "Bg"); FontFamily = new System.Windows.Media.FontFamily("Segoe UI");
        Title = "Paramètres"; Width = 560; SizeToContent = SizeToContent.Height; ResizeMode = ResizeMode.NoResize; WindowStartupLocation = WindowStartupLocation.CenterOwner;
        var s = App.Settings;
        _days.Text = s.WarnDays.ToString(); _km.Text = s.WarnKm.ToString(); _folder.Text = App.BackupFolder(); _auto.IsChecked = s.AutoBackup;
        var sp = new StackPanel { Margin = new Thickness(20) };
        sp.Children.Add(Row("Alerte avant échéance (jours)", _days));
        sp.Children.Add(Row("Alerte avant entretien (km)", _km));
        sp.Children.Add(Row("Dossier de sauvegarde", _folder));
        _auto.Margin = new Thickness(0, 4, 0, 14); sp.Children.Add(_auto);
        sp.Children.Add(new TextBlock { Text = "Données : " + App.Store.DataFolder, Opacity = 0.7, Margin = new Thickness(0, 0, 0, 14), TextWrapping = TextWrapping.Wrap });
        var ok = new Button { Content = "Enregistrer", Style = (Style)Application.Current.Resources["PrimaryButton"], HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(0) };
        ok.Click += (_, _) =>
        {
            if (!int.TryParse(_days.Text, out var d) || d < 0 || !int.TryParse(_km.Text, out var k) || k < 0)
            { MessageBox.Show("Les délais doivent être des nombres positifs.", "Paramètres"); return; }
            s.WarnDays = d; s.WarnKm = k; s.AutoBackup = _auto.IsChecked == true; s.BackupFolder = _folder.Text.Trim();
            App.SaveSettings(); DialogResult = true;
        };
        sp.Children.Add(ok); Content = sp;
    }

    static FrameworkElement Row(string label, FrameworkElement input)
    {
        var d = new DockPanel { Margin = new Thickness(0, 0, 0, 10) };
        d.Children.Add(new TextBlock { Text = label, Width = 200, VerticalAlignment = VerticalAlignment.Center });
        d.Children.Add(input); return d;
    }
}
