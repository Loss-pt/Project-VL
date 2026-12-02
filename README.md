# Parcora - Gestion de parc de véhicules

Logiciel Windows (WPF, .NET 8, SQLite) avec trois espaces : **Transport Manager** (jeu), **Véhicules personnels**, **Transport de voyageurs**.
Cahier des charges : `docs/cahier_des_charges.pdf`. Identité visuelle : `docs/identite/`.

## Structure
- `src/Parcora.Core` : modèles, base SQLite (EF Core), alertes, coûts, import CSV, sauvegardes (testé).
- `src/Parcora.Tests` : tests unitaires xUnit.
- `src/Parcora.App` : application WPF.

## Compiler et lancer (sous Windows)
```
dotnet test src/Parcora.Tests
dotnet run --project src/Parcora.App
```
Exécutable autonome : `dotnet publish src/Parcora.App -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -o publish`
(le workflow GitHub Actions `Build Parcora (Windows)` le produit aussi : artefact `Parcora-win-x64`).

Les données sont dans `%APPDATA%\Parcora` (une base SQLite par espace, `parametres.json`, `sauvegardes/`).

## État d'avancement
Étape 1 (socle) et une grande partie des étapes 2 à 5 du cahier des charges : voir `docs/` et les tickets à venir.
Non fait : notifications Windows en arrière-plan, import Excel (.xlsx), export PDF/Excel, installateur, pièces jointes copiées dans le dossier de données.
