using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Media;
using Parcora.Core.Models;
using Parcora.Core.Services;

namespace Parcora.App;

public sealed class HomeView : UserControl, IDisposable
{
    public event Action<Space>? OpenSpace;
    readonly UniformGrid _cards = new() { Columns = 3, Margin = new Thickness(0, 12, 0, 0) };
    readonly StackPanel _alerts = new();

    public HomeView()
    {
        SetResourceReference(BackgroundProperty, "Bg");
        var root = new StackPanel { Margin = new Thickness(32, 24, 32, 24) };
        root.Children.Add(new TextBlock { Text = "Bienvenue", FontSize = 28, FontWeight = FontWeights.Bold });
        root.Children.Add(new TextBlock { Text = "Choisissez un espace de gestion.", Foreground = (Brush)Application.Current.Resources["Muted"], Margin = new Thickness(0, 2, 0, 0) });
        root.Children.Add(_cards);
        root.Children.Add(new TextBlock { Text = "Échéances à surveiller", FontSize = 18, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 28, 0, 8) });
        root.Children.Add(_alerts);
        Content = new ScrollViewer { VerticalScrollBarVisibility = ScrollBarVisibility.Auto, Content = root };
        Refresh();
    }

    public void Refresh()
    {
        _cards.Children.Clear(); _alerts.Children.Clear();
        int totalAlerts = 0;
        foreach (var space in new[] { Space.Fleet, Space.Personal, Space.Game })
        {
            int vehicles, alerts; List<Alert> list;
            using (var db = App.Store.Open(space))
            {
                vehicles = db.Vehicles.Count();
                list = AlertService.Compute(db, DateTime.Today, App.Settings.WarnDays, App.Settings.WarnKm);
                alerts = list.Count;
            }
            totalAlerts += alerts;
            foreach (var a in list.Take(5))
                _alerts.Children.Add(AlertLine(space, a));
            _cards.Children.Add(Card(space, vehicles, alerts));
        }
        if (totalAlerts == 0)
            _alerts.Children.Add(new TextBlock { Text = "Aucune échéance proche ou dépassée.", Foreground = (Brush)Application.Current.Resources["Muted"] });
    }

    static string Describe(Space s) => s switch
    {
        Space.Fleet => "Bus, autocars et véhicules de service : documents, entretien, pannes, carburant et coûts.",
        Space.Personal => "Véhicules de particuliers : propriétaires, entretien, rappels et documents.",
        _ => "Flotte du jeu en ligne Transport Manager, suivie manuellement."
    };

    FrameworkElement Card(Space s, int vehicles, int alerts)
    {
        var b = new Border { Background = (Brush)Application.Current.Resources["Surface"], BorderBrush = (Brush)Application.Current.Resources["Border"], BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(10), Padding = new Thickness(20), Margin = new Thickness(0, 0, 14, 0) };
        var sp = new StackPanel();
        sp.Children.Add(new TextBlock { Text = s.Fr(), FontSize = 20, FontWeight = FontWeights.Bold, Foreground = (Brush)Application.Current.Resources["Secondary"] });
        sp.Children.Add(new TextBlock { Text = Describe(s), TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 8, 0, 12), MinHeight = 56 });
        sp.Children.Add(new TextBlock { Text = $"{vehicles} véhicule(s)", FontWeight = FontWeights.SemiBold });
        sp.Children.Add(new TextBlock { Text = alerts == 0 ? "Aucune alerte" : $"{alerts} alerte(s)", Foreground = alerts == 0 ? (Brush)Application.Current.Resources["Muted"] : (Brush)Application.Current.Resources["Danger"], Margin = new Thickness(0, 0, 0, 14) });
        var btn = new Button { Content = "Ouvrir", Style = (Style)Application.Current.Resources["PrimaryButton"], HorizontalAlignment = HorizontalAlignment.Left };
        btn.Click += (_, _) => OpenSpace?.Invoke(s);
        sp.Children.Add(btn);
        b.Child = sp; return b;
    }

    static FrameworkElement AlertLine(Space s, Alert a)
    {
        var overdue = a.Level == AlertLevel.Overdue;
        var b = new Border { Background = (Brush)Application.Current.Resources[overdue ? "DangerSoft" : "WarnSoft"], CornerRadius = new CornerRadius(6), Padding = new Thickness(12, 7, 12, 7), Margin = new Thickness(0, 0, 0, 6) };
        var when = a.DaysLeft is int d ? (d < 0 ? $"dépassé de {-d} j" : d == 0 ? "aujourd'hui" : $"dans {d} j") : (a.DueKm is int k ? $"à {k:N0} km" : "");
        b.Child = new TextBlock { Text = $"[{s.Fr()}]  {a.VehicleName} - {a.What}  ({when})" };
        return b;
    }

    public void Dispose() { }
}
