# Parcora - Gestion de parc de véhicules

Logiciel Windows écrit en **Rust** (interface egui, base SQLite) avec trois espaces : **Transport Manager** (jeu), **Véhicules personnels**, **Transport de voyageurs**.
Cahier des charges : `docs/cahier_des_charges.pdf`. Identité visuelle : `docs/identite/`.

## Structure
- `src/` : bibliothèque `parcora` (modèles, SQLite, alertes, coûts, catalogue marques/modèles, import CSV, sauvegardes, mises à jour) et interface `src/ui/`.
- `tests/core.rs` : tests du cœur métier (dont la lecture d'une base créée par l'ancienne version C#).
- `assets/` : logo et icône. `VERSION` : numéro de version, lu par la compilation et par le workflow de release.

## Compiler et lancer
```
cargo test
cargo run --release
```
Le workflow GitHub Actions `Build et release Parcora (Windows)` teste, compile `Parcora.exe` (exécutable autonome) et publie la release `vX.Y.Z` quand `VERSION` change.

## Données
`%APPDATA%\Parcora` : une base SQLite par espace (`transport.db`, `personnel.db`, `jeu.db`), `parametres.json`, `sauvegardes/`.
Le format est identique à celui de la version C# (0.1.x - 0.2.x) : les données existantes sont reprises telles quelles.

## État d'avancement
Fait : les trois espaces, échéances, tableau de bord, import CSV, sauvegarde/restauration, thème clair/sombre, démarrage avec Windows, mises à jour automatiques.
Reste : notifications Windows en arrière-plan, import Excel (.xlsx), exports PDF/Excel, installateur, copie des pièces jointes dans le dossier de données.
