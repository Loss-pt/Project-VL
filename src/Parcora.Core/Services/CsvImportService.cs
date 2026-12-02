using System.Globalization;
using System.Text;
using Parcora.Core.Models;

namespace Parcora.Core.Services;

public record ImportResult(List<Vehicle> Vehicles, List<string> Errors);

/// <summary>Import de véhicules depuis un CSV (séparateur ; ou ,). Colonnes reconnues par leur titre.</summary>
public static class CsvImportService
{
    public static string Norm(string s)
    {
        var d = s.Trim().ToLowerInvariant().Normalize(NormalizationForm.FormD);
        var sb = new StringBuilder();
        foreach (var c in d) if (CharUnicodeInfo.GetUnicodeCategory(c) != UnicodeCategory.NonSpacingMark && char.IsLetterOrDigit(c)) sb.Append(c);
        return sb.ToString();
    }

    public static List<List<string>> ParseCsv(string text, char delim)
    {
        var rows = new List<List<string>>(); var row = new List<string>(); var cur = new StringBuilder(); bool q = false;
        for (int i = 0; i < text.Length; i++)
        {
            var c = text[i];
            if (q) { if (c == '"') { if (i + 1 < text.Length && text[i + 1] == '"') { cur.Append('"'); i++; } else q = false; } else cur.Append(c); }
            else if (c == '"') q = true;
            else if (c == delim) { row.Add(cur.ToString()); cur.Clear(); }
            else if (c == '\n' || c == '\r')
            {
                if (c == '\r' && i + 1 < text.Length && text[i + 1] == '\n') i++;
                row.Add(cur.ToString()); cur.Clear();
                if (row.Any(x => x.Length > 0)) rows.Add(row);
                row = new List<string>();
            }
            else cur.Append(c);
        }
        row.Add(cur.ToString());
        if (row.Any(x => x.Length > 0)) rows.Add(row);
        return rows;
    }

    static T? ParseEnum<T>(string v, Func<T, string> label) where T : struct, Enum
    {
        var n = Norm(v);
        foreach (var e in Enum.GetValues<T>()) if (Norm(label(e)) == n || Norm(e.ToString()) == n) return e;
        return null;
    }

    public static ImportResult ImportVehicles(string text, VehicleCategory defaultCategory)
    {
        var errors = new List<string>(); var list = new List<Vehicle>();
        var first = text.Split('\n', 2)[0];
        var delim = first.Count(c => c == ';') >= first.Count(c => c == ',') ? ';' : ',';
        var rows = ParseCsv(text.TrimStart('﻿'), delim);
        if (rows.Count < 2) { errors.Add("Le fichier ne contient aucune ligne de données."); return new(list, errors); }
        var map = new Dictionary<string, int>();
        for (int i = 0; i < rows[0].Count; i++) map[Norm(rows[0][i])] = i;
        string? Get(List<string> r, params string[] keys)
        {
            foreach (var k in keys) if (map.TryGetValue(k, out var i) && i < r.Count && r[i].Trim().Length > 0) return r[i].Trim();
            return null;
        }
        for (int n = 1; n < rows.Count; n++)
        {
            var r = rows[n]; var line = n + 1;
            var name = Get(r, "nom", "name", "vehicule");
            var plate = Get(r, "immatriculation", "plaque", "immat");
            var brand = Get(r, "marque"); var model = Get(r, "modele");
            if (name == null && plate == null && brand == null && model == null) { errors.Add($"Ligne {line} : ni marque, modèle, nom ni immatriculation, ignorée."); continue; }
            var v = new Vehicle { Name = name ?? "", Plate = plate, Category = defaultCategory,
                Brand = brand, Model = model, Vin = Get(r, "vin"), FleetNumber = Get(r, "numero", "nparc", "numeroparc", "parc"), Notes = Get(r, "notes", "remarques") };
            var y = Get(r, "annee"); if (y != null) { if (int.TryParse(y, out var yy)) v.Year = yy; else errors.Add($"Ligne {line} : année invalide « {y} »."); }
            var km = Get(r, "km", "kilometrage"); if (km != null) { if (int.TryParse(km.Replace(" ", ""), out var kk)) v.Mileage = kk; else errors.Add($"Ligne {line} : kilométrage invalide « {km} »."); }
            var cat = Get(r, "categorie", "type"); if (cat != null) { var c = ParseEnum<VehicleCategory>(cat, x => x.Fr()); if (c.HasValue) v.Category = c.Value; else errors.Add($"Ligne {line} : catégorie inconnue « {cat} »."); }
            var en = Get(r, "energie", "carburant", "motorisation"); if (en != null) { var e = ParseEnum<EnergyType>(en, x => x.Fr()); if (e.HasValue) v.Energy = e.Value; else errors.Add($"Ligne {line} : énergie inconnue « {en} »."); }
            list.Add(v);
        }
        return new(list, errors);
    }
}
