using Parcora.Core.Models;

namespace Parcora.Core.Services;

/// <summary>Marques et modèles proposés à la saisie (bus, autocars, midibus, véhicules de service). Liste indicative : la saisie libre reste possible.</summary>
public static class VehicleCatalog
{
    record B(string Name, string[] Urban, string[] Coach, string[] Midi);
    static string[] L(params string[] x) => x;
    static readonly string[] None = Array.Empty<string>();

    static readonly B[] Buses =
    {
        new("Alexander Dennis", L("Enviro100EV","Enviro200","Enviro200 MMC","Enviro300","Enviro400","Enviro400 City","Enviro400 MMC","Enviro500"), L("Enviro300 Intercity"), L("Enviro100","Enviro200 Midi")),
        new("BMC", L("Procity","Neocity"), L("Probus","Tourliner"), L("Belde")),
        new("Bluebus", L("12 m"), None, L("5SE","6SE")),
        new("BYD", L("K7","K8","K9"), None, None),
        new("Bova", None, L("Futura","Lexio","Magiq","Synergy"), None),
        new("CaetanoBus", L("City Gold","e.City Gold","H2.City Gold"), L("Compass","Levante","Optimo"), None),
        new("Ebusco", L("2.2","3.0"), None, None),
        new("Hess", L("lighTram","lighTram 19 DC","lighTram 25","swissTrolley plus"), None, None),
        new("Heuliez Bus", L("GX 127","GX 137","GX 187","GX 217","GX 317","GX 327","GX 337","GX 337 Hybride","GX 337 Electrique","GX 427","GX 437","GX 437 Electrique"), None, L("GX 117","Access'Bus")),
        new("Hyundai", L("Elec City"), L("Universe"), L("County","Elec City Town")),
        new("Irisbus", L("Agora","Citelis","Citelis 12","Citelis 18","Cityclass","Crealis"), L("Ares","Arway","Axer","Crossway","Evadys","Iliade","Magelys","Proway","Récréo"), L("Domino","Midys")),
        new("Irizar", L("ie bus","ie tram"), L("Century","i3","i4","i5","i6","i6S","i8","PB"), None),
        new("Iveco Bus", L("Crealis","Citelis","E-Way","E-Way 12","E-Way 18","Urbanway","Urbanway 10.5","Urbanway 12","Urbanway 18"), L("Arway","Crossway","Crossway LE","Crossway Line","Crossway Pop","Evadys","Magelys","Récréo"), L("Daily Line","Daily Minibus","Daily Tourys","Streetway")),
        new("Karsan", L("e-ATA 10","e-ATA 12","e-ATA 18"), None, L("ATAK","e-ATAK","e-JEST","JEST","Star")),
        new("MAN", L("Lion's City","Lion's City E","Lion's City G","Lion's City GL","Lion's City Hybrid","Lion's City L","Lion's City Suburban"), L("Lion's Coach","Lion's Coach C","Lion's Coach L","Lion's Intercity","Lion's Intercity LE","Lion's Regio","Lion's Regio C","Lion's Regio L"), None),
        new("Mercedes-Benz", L("Capacity","Capacity L","Citaro","Citaro G","Citaro Hybrid","Citaro K","Citaro NGT","Conecto","Conecto G","eCitaro","eCitaro G"), L("Integro","Intouro","Tourismo","Tourino","Travego"), L("Sprinter City 35","Sprinter City 45","Sprinter City 65","Sprinter Transfer 45","Sprinter Travel 45","Sprinter Travel 65")),
        new("Neoplan", L("Centroliner","Metroliner"), L("Cityliner","Jetliner","Skyliner","Starliner","Tourliner","Transliner","Trendliner"), None),
        new("Optare", L("MetroCity","MetroCity EV","Metrodecker","Tempo"), None, L("Solo","Versa")),
        new("Otokar", L("Kent C","Kent LF"), L("Doruk","Navigo","Territo","Vectio"), L("Centro","Sultan")),
        new("Renault", L("Agora L","Agora S","PR100","PR180","R312","SC10","SC270"), L("FR1","Ares","Iliade","Tracer"), L("Master")),
        new("Scania", L("Citywide LE","Citywide LE Suburban","Citywide LF","Citywide LF Articulated","Citywide LF Hybrid","OmniCity","OmniLink"), L("Interlink HD","Interlink LD","Interlink MD","OmniExpress","Touring"), None),
        new("Setra", L("S 415 LE business","S 415 NF"), L("S 415 GT","S 415 GT-HD","S 415 H","S 415 UL","S 416 GT-HD","S 416 H","S 417 GT-HD","S 417 HDH","S 431 DT","S 511 HD","S 515 HD","S 516 HD","S 516 HDH","S 517 HD","S 517 HDH","S 519 HD","S 531 DT"), L("S 415 UL")),
        new("Solaris", L("Trollino 12","Trollino 18","Urbino 10.5","Urbino 12","Urbino 12 Electric","Urbino 12 Hybrid","Urbino 12 Hydrogen","Urbino 12 LE","Urbino 15 LE","Urbino 18","Urbino 18 Electric","Urbino 18 Hybrid"), L("InterUrbino 12","InterUrbino 12 LE","Vacanza"), L("Alpino","Urbino 8.9 LE","Urbino 9 LE","Urbino 10.5")),
        new("Sunsundegui", None, L("Astral","SC5","SC7","Sideral"), None),
        new("Temsa", L("Avenue","Avenue EV","Avenue Electron"), L("HD","LD","Maraton","Safari"), L("MD9","MD9 electriCITY","Prestij","TS 30","TS 35")),
        new("VDL", L("Citea LLE-99","Citea LLE-115","Citea LLE-120","Citea SLE-120","Citea SLF-120","Citea SLF-120 Electric","Citea SLFA-180","Citea SLFA-181 Electric","Citea XLE-145 Electric"), L("Futura FDD2","Futura FHD2","Futura FMD2"), None),
        new("Van Hool", L("A 300 Hybrid","A 308","A 309","A 330","A 330 Fuel Cell","A 360","AG 300","AG 500","EX 15 H","EX 16 H","EX 17 H"), L("CX 35","CX 45","TDX 25 Astromega","TX 16 Alicron","TX 17 Alicron","TX 18 Alicron","TX 19 Alicron","TX 21 Astromega","TX 27 Astromega"), None),
        new("Volvo", L("7700","7700 Hybrid","7900","7900 Electric","7900 Electric Articulated","7900 Hybrid","8900 LE"), L("8700","8900","9500","9700","9900"), None),
        new("Wrightbus", L("Eclipse","Gemini","Kite Hydroliner","SRM","StreetAir","StreetCar","StreetDeck","StreetDeck Hydroliner","StreetLite"), None, L("StreetLite Micro")),
        new("Yutong", L("E8","E10","E12","ICe12","U12"), L("GT12","T13","TC12","TCe12","ZK6122H9","ZK6128H"), None),
    };

    static readonly Dictionary<string, string[]> Service = new(StringComparer.OrdinalIgnoreCase)
    {
        ["Citroën"] = L("Berlingo","C3","C4","Jumper","Jumpy","ë-Berlingo","ë-Jumpy"),
        ["Dacia"] = L("Duster","Jogger","Sandero","Spring"),
        ["Fiat"] = L("500","Doblo","Ducato","Panda","Scudo"),
        ["Ford"] = L("Focus","Kuga","Transit","Transit Connect","Transit Custom","E-Transit"),
        ["Mercedes-Benz"] = L("Citan","Classe A","eVito","Sprinter","Vito"),
        ["Nissan"] = L("Leaf","Primastar","Townstar"),
        ["Opel"] = L("Combo","Movano","Vivaro"),
        ["Peugeot"] = L("2008","208","308","Boxer","e-Expert","e-Partner","Expert","Partner","Rifter"),
        ["Renault"] = L("Captur","Clio","Kangoo","Kangoo E-Tech","Master","Master E-Tech","Mégane","Trafic","Zoé"),
        ["Tesla"] = L("Model 3","Model Y"),
        ["Toyota"] = L("Corolla","Hilux","Proace","Yaris"),
        ["Volkswagen"] = L("Caddy","Crafter","Golf","Passat","Transporter"),
    };

    static string[] ForCategory(B b, VehicleCategory c) => c switch
    {
        VehicleCategory.UrbanBus or VehicleCategory.ArticulatedBus => b.Urban,
        VehicleCategory.Coach => b.Coach,
        VehicleCategory.Midibus => b.Midi,
        _ => b.Urban.Concat(b.Coach).Concat(b.Midi).Distinct().ToArray()
    };

    static IEnumerable<string> Sorted(IEnumerable<string> x) => x.Distinct(StringComparer.OrdinalIgnoreCase).OrderBy(s => s, StringComparer.CurrentCultureIgnoreCase);

    public static IReadOnlyList<string> Brands(VehicleCategory c)
    {
        if (c == VehicleCategory.ServiceVehicle) return Sorted(Service.Keys).ToList();
        var brands = Buses.Where(b => ForCategory(b, c).Length > 0).Select(b => b.Name);
        if (c == VehicleCategory.Other) brands = brands.Concat(Service.Keys);
        return Sorted(brands).ToList();
    }

    public static IReadOnlyList<string> Models(VehicleCategory c, string? brand)
    {
        var all = new List<string>();
        bool service = c is VehicleCategory.ServiceVehicle or VehicleCategory.Other;
        bool bus = c != VehicleCategory.ServiceVehicle;
        if (bus)
            foreach (var b in Buses.Where(b => string.IsNullOrWhiteSpace(brand) || b.Name.Equals(brand.Trim(), StringComparison.OrdinalIgnoreCase)))
                all.AddRange(ForCategory(b, c));
        if (service)
            foreach (var kv in Service.Where(kv => string.IsNullOrWhiteSpace(brand) || kv.Key.Equals(brand!.Trim(), StringComparison.OrdinalIgnoreCase)))
                all.AddRange(kv.Value);
        // marque connue mais sans modèle dans cette catégorie : on propose tous ses modèles
        if (all.Count == 0 && !string.IsNullOrWhiteSpace(brand))
            foreach (var b in Buses.Where(b => b.Name.Equals(brand.Trim(), StringComparison.OrdinalIgnoreCase)))
                all.AddRange(b.Urban.Concat(b.Coach).Concat(b.Midi));
        return Sorted(all).ToList();
    }
}
