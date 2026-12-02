using System.Collections.ObjectModel;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Data;
using System.Windows.Media;
using Microsoft.EntityFrameworkCore;
using Microsoft.Win32;
using Parcora.Core.Data;
using Parcora.Core.Models;
using Parcora.Core.Services;

namespace Parcora.App;

public record EnumItem(object Value, string Label);

/// <summary>Écran d'un espace : onglets éditables (véhicules, documents, interventions…) et tableau de bord.</summary>
public sealed class SpaceView : UserControl, IDisposable
{
    readonly Space _space;
    readonly ParcoraDbContext _db;
    readonly AppSettings _settings;
    readonly TabControl _tabs = new() { Margin = new Thickness(16, 0, 16, 16) };
    readonly List<DataGrid> _grids = new();
    readonly DataGrid _alertGrid = new() { IsReadOnly = true, CanUserAddRows = false };
    readonly StackPanel _dashboard = new() { Margin = new Thickness(16) };
    readonly TextBlock _status = new() { Margin = new Thickness(16, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center };

    public event Action? BackRequested;

    public SpaceView(Space space, SpaceStore store, AppSettings settings)
    {
        SetResourceReference(BackgroundProperty, "Bg");
        _space = space; _settings = settings; _db = store.Open(space);
        _db.Vehicles.Load(); _db.Owners.Load(); _db.Documents.Load(); _db.Plans.Load();
        _db.Interventions.Load(); _db.FuelEntries.Load(); _db.Breakdowns.Load();

        var top = new DockPanel { Margin = new Thickness(16, 12, 16, 8) };
        var back = new Button { Content = "← Accueil", Style = Sty("GhostButton") }; back.Click += (_, _) => { Save(); BackRequested?.Invoke(); };
        var save = new Button { Content = "Enregistrer", Style = Sty("PrimaryButton") }; save.Click += (_, _) => { if (Save()) SetStatus("Enregistré."); };
        var imp = new Button { Content = "Importer un CSV…", Style = Sty("GhostButton") }; imp.Click += (_, _) => ImportCsv();
        var title = new TextBlock { Text = space.Fr(), FontSize = 22, FontWeight = FontWeights.Bold, Margin = new Thickness(8, 0, 16, 0), VerticalAlignment = VerticalAlignment.Center };
        top.Children.Add(back); top.Children.Add(title); top.Children.Add(save); top.Children.Add(imp); top.Children.Add(_status);

        BuildTabs();
        _tabs.SelectionChanged += (s, e) => { if (e.Source == _tabs) { Save(); RefreshComputed(); } };

        var dock = new DockPanel();
        DockPanel.SetDock(top, Dock.Top);
        dock.Children.Add(top); dock.Children.Add(_tabs);
        Content = dock;
        RefreshComputed();
    }

    static Style Sty(string key) => (Style)Application.Current.Resources[key];
    void SetStatus(string t) => _status.Text = t;

    // ---------- Onglets ----------
    void BuildTabs()
    {
        if (_space == Space.Personal) AddTab("Propriétaires", OwnerGrid());
        AddTab("Véhicules", VehicleGrid());
        if (_space != Space.Game)
        {
            AddTab("Documents", DocumentGrid());
            AddTab("Plan d'entretien", PlanGrid());
            AddTab("Interventions", InterventionGrid());
        }
        if (_space == Space.Fleet) { AddTab("Carburant", FuelGrid()); AddTab("Pannes", BreakdownGrid()); }
        if (_space != Space.Game)
        {
            _alertGrid.Columns.Add(Text("Véhicule", "Vehicle", 180)); _alertGrid.Columns.Add(Text("Échéance", "What", 280));
            _alertGrid.Columns.Add(Text("Date", "DueDate", 110)); _alertGrid.Columns.Add(Text("Km", "DueKm", 90));
            _alertGrid.Columns.Add(Text("Statut", "State", 160));
            var rs = new Style(typeof(DataGridRow));
            var overdue = new DataTrigger { Binding = new Binding("Level"), Value = AlertLevel.Overdue };
            overdue.Setters.Add(new Setter(Control.BackgroundProperty, new DynamicResourceExtension("DangerSoft")));
            var soon = new DataTrigger { Binding = new Binding("Level"), Value = AlertLevel.Soon };
            soon.Setters.Add(new Setter(Control.BackgroundProperty, new DynamicResourceExtension("WarnSoft")));
            rs.Triggers.Add(overdue); rs.Triggers.Add(soon); _alertGrid.RowStyle = rs;
            AddTab("Échéances", _alertGrid);
        }
        AddTab("Tableau de bord", new ScrollViewer { Content = _dashboard, VerticalScrollBarVisibility = ScrollBarVisibility.Auto });
    }

    void AddTab(string header, UIElement content)
    {
        if (content is DataGrid g && !_grids.Contains(g) && g != _alertGrid) _grids.Add(g);
        _tabs.Items.Add(new TabItem { Header = header, Content = new Border { Padding = new Thickness(0, 8, 0, 0), Child = content } });
    }

    DataGrid MakeGrid<T>(ObservableCollection<T> items, params DataGridColumn[] cols) where T : class
    {
        var g = new DataGrid { ItemsSource = items, CanUserAddRows = true, CanUserDeleteRows = true, ColumnWidth = DataGridLength.Auto };
        foreach (var c in cols) g.Columns.Add(c);
        return g;
    }

    DataGrid OwnerGrid() => MakeGrid(_db.Owners.Local.ToObservableCollection(), Text("Nom", "Name", 200), Text("Contact", "Contact", 260));

    DataGrid VehicleGrid()
    {
        var cols = new List<DataGridColumn>();
        VehicleCategory[] cats; VehicleCategory def;
        switch (_space)
        {
            case Space.Game:
                cats = new[] { VehicleCategory.UrbanBus, VehicleCategory.ArticulatedBus, VehicleCategory.Midibus, VehicleCategory.Coach, VehicleCategory.ServiceVehicle, VehicleCategory.Other }; def = VehicleCategory.UrbanBus;
                cols.AddRange(new DataGridColumn[] { Combo("Catégorie", "Category", Items(cats, c => c.Fr())), Suggest("Marque", "Brand", false, 150), Suggest("Modèle", "Model", true, 170),
                    Text("Prix d'achat", "PurchasePrice", 100), Date("Date d'achat", "PurchaseDate"), Text("Usure %", "Wear", 70), Text("Confort %", "Comfort", 80), Text("Places", "SeatsSitting", 70),
                    Combo("Statut", "Status", Items(Vals<VehicleStatus>(), s => s.Fr())), Text("Notes", "Notes", 200) });
                break;
            case Space.Personal:
                cats = new[] { VehicleCategory.Car, VehicleCategory.Motorcycle, VehicleCategory.Van, VehicleCategory.Other }; def = VehicleCategory.Car;
                cols.AddRange(new DataGridColumn[] { new DataGridComboBoxColumn { Header = "Propriétaire", ItemsSource = _db.Owners.Local.ToObservableCollection(), SelectedValuePath = "Id", DisplayMemberPath = "Name", SelectedValueBinding = new Binding("OwnerId") },
                    Text("Nom", "Name", 140), Text("Marque", "Brand", 100), Text("Modèle", "Model", 110), Combo("Catégorie", "Category", Items(cats, c => c.Fr())), Text("Immatriculation", "Plate", 110),
                    Text("VIN", "Vin", 130), Text("Année", "Year", 60), Text("Km", "Mileage", 80), Combo("Énergie", "Energy", Items(Vals<EnergyType>(), e => e.Fr())),
                    Combo("Statut", "Status", Items(Vals<VehicleStatus>(), s => s.Fr())), Text("Notes", "Notes", 200) });
                break;
            default:
                cats = new[] { VehicleCategory.UrbanBus, VehicleCategory.ArticulatedBus, VehicleCategory.Midibus, VehicleCategory.Coach, VehicleCategory.ServiceVehicle }; def = VehicleCategory.UrbanBus;
                cols.AddRange(new DataGridColumn[] { Text("N° parc", "FleetNumber", 70), Combo("Catégorie", "Category", Items(cats, c => c.Fr())), Suggest("Marque", "Brand", false, 150), Suggest("Modèle", "Model", true, 170),
                    Text("Immatriculation", "Plate", 110), Text("VIN", "Vin", 130), Text("Année", "Year", 60), Text("Km", "Mileage", 80), Combo("Énergie", "Energy", Items(Vals<EnergyType>(), e => e.Fr())),
                    Text("Assises", "SeatsSitting", 65), Text("Debout", "SeatsStanding", 65), Text("Norme Euro", "EuroNorm", 80), Combo("Statut", "Status", Items(Vals<VehicleStatus>(), s => s.Fr())) });
                break;
        }
        var g = MakeGrid(_db.Vehicles.Local.ToObservableCollection(), cols.ToArray());
        g.InitializingNewItem += (_, e) => { if (e.NewItem is Vehicle v) v.Category = def; };
        return g;
    }

    DataGridComboBoxColumn VehicleCol() => new() { Header = "Véhicule", ItemsSource = _db.Vehicles.Local.ToObservableCollection(), SelectedValuePath = "Id", DisplayMemberPath = "Display", SelectedValueBinding = new Binding("VehicleId") };

    DataGrid DocumentGrid() => MakeGrid(_db.Documents.Local.ToObservableCollection(), VehicleCol(), Combo("Type", "Type", Items(Vals<DocumentType>(), t => t.Fr())),
        Text("Libellé", "Label", 160), Date("Échéance", "DueDate"), Text("Fichier joint (chemin)", "FilePath", 260));
    DataGrid PlanGrid() => MakeGrid(_db.Plans.Local.ToObservableCollection(), VehicleCol(), Text("Tâche", "Task", 180), Text("Tous les (km)", "EveryKm", 100), Text("Tous les (jours)", "EveryDays", 110),
        Date("Dernière fois (date)", "LastDoneDate"), Text("Dernière fois (km)", "LastDoneKm", 120));
    DataGrid InterventionGrid() => MakeGrid(_db.Interventions.Local.ToObservableCollection(), VehicleCol(), Date("Date", "Date"), Combo("Type", "Type", Items(Vals<InterventionType>(), t => t.Fr())),
        Text("Description", "Description", 220), Text("Atelier", "Workshop", 130), Text("Coût (€)", "Cost", 80), Text("Km", "Mileage", 80), Text("Immobilisation (j)", "DowntimeDays", 110));
    DataGrid FuelGrid() => MakeGrid(_db.FuelEntries.Local.ToObservableCollection(), VehicleCol(), Date("Date", "Date"), Text("Quantité (L / kWh / kg)", "Quantity", 150), Text("Montant (€)", "Amount", 100),
        Text("Km", "Mileage", 90), new DataGridCheckBoxColumn { Header = "Plein complet", Binding = new Binding("FullTank") });
    DataGrid BreakdownGrid() => MakeGrid(_db.Breakdowns.Local.ToObservableCollection(), VehicleCol(), Date("Date", "Date"), Text("Description", "Description", 280),
        Combo("Statut", "Status", Items(Vals<BreakdownStatus>(), s => s.Fr())), Date("Résolue le", "ResolvedDate"));

    // ---------- Colonnes ----------
    static DataGridTextColumn Text(string header, string path, double width) => new()
    {
        Header = header, Width = width,
        Binding = new Binding(path) { TargetNullValue = "", UpdateSourceTrigger = UpdateSourceTrigger.LostFocus, ValidatesOnExceptions = true }
    };


    // ---------- Marque / Modèle : liste de propositions + saisie libre ----------
    sealed class BrandsConverter : IValueConverter
    {
        public object Convert(object v, Type t, object p, System.Globalization.CultureInfo c) => VehicleCatalog.Brands(v is VehicleCategory cat ? cat : VehicleCategory.Other);
        public object ConvertBack(object v, Type t, object p, System.Globalization.CultureInfo c) => throw new NotSupportedException();
    }

    sealed class ModelsConverter : IMultiValueConverter
    {
        public object Convert(object[] v, Type t, object p, System.Globalization.CultureInfo c) =>
            VehicleCatalog.Models(v.Length > 1 && v[1] is VehicleCategory cat ? cat : VehicleCategory.Other, v.Length > 0 ? v[0] as string : null);
        public object[] ConvertBack(object v, Type[] t, object p, System.Globalization.CultureInfo c) => throw new NotSupportedException();
    }

    /// <summary>Colonne avec liste déroulante éditable : on choisit dans le catalogue (la frappe filtre par préfixe) ou on tape librement.</summary>
    static DataGridTemplateColumn Suggest(string header, string path, bool models, double width)
    {
        var read = new FrameworkElementFactory(typeof(TextBlock));
        read.SetBinding(TextBlock.TextProperty, new Binding(path));
        read.SetValue(FrameworkElement.MarginProperty, new Thickness(6, 0, 6, 0));
        read.SetValue(FrameworkElement.VerticalAlignmentProperty, VerticalAlignment.Center);

        var edit = new FrameworkElementFactory(typeof(ComboBox));
        edit.SetValue(ComboBox.IsEditableProperty, true);
        edit.SetValue(ComboBox.IsTextSearchEnabledProperty, true);
        edit.SetBinding(ComboBox.TextProperty, new Binding(path) { Mode = BindingMode.TwoWay, UpdateSourceTrigger = UpdateSourceTrigger.PropertyChanged });
        if (models)
        {
            var mb = new MultiBinding { Converter = new ModelsConverter() };
            mb.Bindings.Add(new Binding("Brand")); mb.Bindings.Add(new Binding("Category"));
            edit.SetBinding(ItemsControl.ItemsSourceProperty, mb);
        }
        else edit.SetBinding(ItemsControl.ItemsSourceProperty, new Binding("Category") { Converter = new BrandsConverter() });
        edit.AddHandler(FrameworkElement.LoadedEvent, new RoutedEventHandler((s, e) =>
        {
            if (s is ComboBox cb) { cb.Focus(); cb.IsDropDownOpen = true; }
        }));
        return new DataGridTemplateColumn { Header = header, Width = width, CellTemplate = new DataTemplate { VisualTree = read }, CellEditingTemplate = new DataTemplate { VisualTree = edit } };
    }

    static DataGridComboBoxColumn Combo(string header, string path, List<EnumItem> items) => new()
    {
        Header = header, ItemsSource = items, SelectedValuePath = "Value", DisplayMemberPath = "Label", SelectedValueBinding = new Binding(path)
    };

    static DataGridTemplateColumn Date(string header, string path)
    {
        var f = new FrameworkElementFactory(typeof(DatePicker));
        f.SetBinding(DatePicker.SelectedDateProperty, new Binding(path) { Mode = BindingMode.TwoWay, UpdateSourceTrigger = UpdateSourceTrigger.PropertyChanged });
        f.SetValue(Control.BorderThicknessProperty, new Thickness(0));
        return new DataGridTemplateColumn { Header = header, Width = 140, CellTemplate = new DataTemplate { VisualTree = f } };
    }

    static IEnumerable<T> Vals<T>() where T : struct, Enum => System.Enum.GetValues<T>();
    static List<EnumItem> Items<T>(IEnumerable<T> values, Func<T, string> label) where T : struct, Enum => values.Select(v => new EnumItem(v, label(v))).ToList();

    // ---------- Données ----------
    public bool Save()
    {
        foreach (var g in _grids) { g.CommitEdit(DataGridEditingUnit.Row, true); }
        try { _db.SaveChanges(); return true; }
        catch (Exception ex)
        {
            var msg = (ex.InnerException ?? ex).Message;
            if (msg.Contains("FOREIGN KEY", StringComparison.OrdinalIgnoreCase))
                msg = "Une ligne n'est pas rattachée à un véhicule (ou à un propriétaire). Choisissez-le dans la liste déroulante, ou supprimez la ligne.";
            SetStatus("⚠ Non enregistré : " + msg);
            MessageBox.Show(msg, "Enregistrement impossible", MessageBoxButton.OK, MessageBoxImage.Warning);
            return false;
        }
    }

    void RefreshComputed()
    {
        foreach (var g in _grids) g.Items.Refresh();
        if (_space == Space.Game) { BuildDashboard(new List<Alert>()); return; }
        var alerts = AlertService.Compute(_db, DateTime.Today, _settings.WarnDays, _settings.WarnKm);
        _alertGrid.ItemsSource = alerts.Select(a => new
        {
            Vehicle = a.VehicleName, a.What, DueDate = a.DueDate?.ToString("dd/MM/yyyy") ?? "", DueKm = a.DueKm?.ToString("N0") ?? "", a.Level,
            State = a.Level == AlertLevel.Overdue ? (a.DaysLeft is int d ? $"Dépassé de {-d} j" : "Dépassé") : a.DaysLeft is int d2 ? (d2 == 0 ? "Aujourd'hui" : $"Dans {d2} j") : "Bientôt"
        }).ToList();
        BuildDashboard(alerts);
    }

    void ImportCsv()
    {
        var dlg = new OpenFileDialog { Filter = "Fichiers CSV (*.csv)|*.csv|Tous les fichiers|*.*" };
        if (dlg.ShowDialog() != true) return;
        var def = _space == Space.Personal ? VehicleCategory.Car : VehicleCategory.UrbanBus;
        var r = CsvImportService.ImportVehicles(System.IO.File.ReadAllText(dlg.FileName), def);
        var msg = $"{r.Vehicles.Count} véhicule(s) prêt(s) à être importés.";
        if (r.Errors.Count > 0) msg += $"\n\n{r.Errors.Count} avertissement(s) :\n" + string.Join("\n", r.Errors.Take(10));
        if (r.Vehicles.Count == 0) { MessageBox.Show(msg, "Import CSV"); return; }
        if (MessageBox.Show(msg + "\n\nImporter ?", "Import CSV", MessageBoxButton.YesNo) != MessageBoxResult.Yes) return;
        foreach (var v in r.Vehicles) _db.Vehicles.Add(v);
        if (Save()) { SetStatus($"{r.Vehicles.Count} véhicule(s) importé(s)."); RefreshComputed(); }
    }

    // ---------- Tableau de bord ----------
    void BuildDashboard(List<Alert> alerts)
    {
        _dashboard.Children.Clear();
        var vs = _db.Vehicles.Local.ToList();
        var tiles = new WrapPanel();
        tiles.Children.Add(Tile("Véhicules", vs.Count.ToString()));
        tiles.Children.Add(Tile("En service", vs.Count(v => v.Status == VehicleStatus.InService).ToString()));
        if (_space == Space.Game) tiles.Children.Add(Tile("Valeur du parc", vs.Sum(v => v.PurchasePrice ?? 0).ToString("C0")));
        else
        {
            tiles.Children.Add(Tile("Immobilisés", vs.Count(v => v.Status == VehicleStatus.Immobilised).ToString()));
            tiles.Children.Add(Tile("Alertes", alerts.Count.ToString(), alerts.Count > 0));
            var costs = vs.Select(v => CostService.For(v)).ToList();
            tiles.Children.Add(Tile("Coûts cumulés", (costs.Sum(c => c.Fuel) + costs.Sum(c => c.Maintenance)).ToString("C0")));
        }
        _dashboard.Children.Add(tiles);

        _dashboard.Children.Add(Heading("Répartition par catégorie"));
        Bars(vs.GroupBy(v => v.Category.Fr()).Select(g => (g.Key, (double)g.Count())).ToList(), "{0:N0}");
        _dashboard.Children.Add(Heading("Répartition par statut"));
        Bars(vs.GroupBy(v => v.Status.Fr()).Select(g => (g.Key, (double)g.Count())).ToList(), "{0:N0}");

        if (_space == Space.Game)
        {
            _dashboard.Children.Add(Heading("Usure moyenne par catégorie (%)"));
            Bars(vs.Where(v => v.Wear.HasValue).GroupBy(v => v.Category.Fr()).Select(g => (g.Key, g.Average(v => (double)v.Wear!.Value))).ToList(), "{0:N0} %");
            return;
        }

        _dashboard.Children.Add(Heading("Coûts mensuels (6 derniers mois)"));
        var months = Enumerable.Range(0, 6).Select(i => new DateTime(DateTime.Today.Year, DateTime.Today.Month, 1).AddMonths(-5 + i)).ToList();
        Bars(months.Select(m => (m.ToString("MMM yyyy"),
            (double)(_db.FuelEntries.Local.Where(f => f.Date.Year == m.Year && f.Date.Month == m.Month).Sum(f => f.Amount) +
                     _db.Interventions.Local.Where(i => i.Date.Year == m.Year && i.Date.Month == m.Month).Sum(i => i.Cost)))).ToList(), "{0:N0} €");

        _dashboard.Children.Add(Heading("Coûts par véhicule"));
        var grid = new DataGrid { IsReadOnly = true, CanUserAddRows = false, MaxHeight = 300 };
        foreach (var (h, p) in new[] { ("Véhicule", "Name"), ("Carburant (€)", "Fuel"), ("Entretien (€)", "Maint"), ("Distance (km)", "Km"), ("Conso /100 km", "Conso"), ("Coût / km (€)", "PerKm") })
            grid.Columns.Add(new DataGridTextColumn { Header = h, Binding = new Binding(p), Width = DataGridLength.Auto });
        grid.ItemsSource = vs.Select(v => { var c = CostService.For(v); return new { Name = v.Display, Fuel = c.Fuel.ToString("N2"), Maint = c.Maintenance.ToString("N2"), Km = c.DistanceKm.ToString("N0"),
            Conso = c.ConsumptionPer100?.ToString("N1") ?? "-", PerKm = c.CostPerKm?.ToString("N2") ?? "-" }; }).ToList();
        _dashboard.Children.Add(grid);
    }

    static TextBlock Heading(string t) => new() { Text = t, FontSize = 16, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 22, 0, 8) };

    static FrameworkElement Tile(string label, string value, bool warn = false)
    {
        var b = new Border { Background = (Brush)Application.Current.Resources["Surface"], BorderBrush = (Brush)Application.Current.Resources["Border"], BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(8), Padding = new Thickness(18, 12, 18, 12), Margin = new Thickness(0, 0, 12, 12), MinWidth = 140 };
        var sp = new StackPanel();
        sp.Children.Add(new TextBlock { Text = label, Foreground = (Brush)Application.Current.Resources["Muted"] });
        sp.Children.Add(new TextBlock { Text = value, FontSize = 26, FontWeight = FontWeights.Bold, Foreground = warn ? (Brush)Application.Current.Resources["Danger"] : (Brush)Application.Current.Resources["Primary"] });
        b.Child = sp; return b;
    }

    void Bars(List<(string Label, double Value)> data, string fmt)
    {
        if (data.Count == 0) { _dashboard.Children.Add(new TextBlock { Text = "Aucune donnée.", Foreground = (Brush)Application.Current.Resources["Muted"] }); return; }
        var max = Math.Max(data.Max(d => d.Value), 0.0001);
        foreach (var (label, value) in data)
        {
            var row = new Grid { Margin = new Thickness(0, 0, 0, 4), MaxWidth = 700, HorizontalAlignment = HorizontalAlignment.Left };
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(170) });
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star), MinWidth = 400 });
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(90) });
            row.Children.Add(new TextBlock { Text = label, VerticalAlignment = VerticalAlignment.Center });
            var track = new Grid { Height = 18 };
            var bar = new Border { Background = (Brush)Application.Current.Resources["Secondary"], CornerRadius = new CornerRadius(3), HorizontalAlignment = HorizontalAlignment.Left };
            bar.SetBinding(FrameworkElement.WidthProperty, new Binding("ActualWidth") { Source = track, Converter = new FractionConverter(), ConverterParameter = value / max });
            track.Children.Add(bar); Grid.SetColumn(track, 1); row.Children.Add(track);
            var val = new TextBlock { Text = string.Format(fmt, value), HorizontalAlignment = HorizontalAlignment.Right, VerticalAlignment = VerticalAlignment.Center };
            Grid.SetColumn(val, 2); row.Children.Add(val);
            _dashboard.Children.Add(row);
        }
    }

    sealed class FractionConverter : IValueConverter
    {
        public object Convert(object v, Type t, object p, System.Globalization.CultureInfo c) => Math.Max(2, (double)v * (double)p);
        public object ConvertBack(object v, Type t, object p, System.Globalization.CultureInfo c) => throw new NotSupportedException();
    }

    public void Dispose() { try { _db.SaveChanges(); } catch { } _db.Dispose(); Microsoft.Data.Sqlite.SqliteConnection.ClearAllPools(); }
}
