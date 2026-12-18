# Journal des versions

Chaque mise à jour incrémente le numéro dans le fichier `VERSION` ; le workflow GitHub publie alors automatiquement une release `vX.Y.Z` avec `Parcora.exe`.

## 0.18.0 - 18 décembre 2026
- Nouvelle interface sur tout le logiciel : coins arrondis, nouvelles couleurs claires et sombres, boutons en pastilles.
- Nouvel accueil : trois grandes cartes colorées (Transport Manager, Véhicules personnels, Transport de voyageurs) avec leur icône, le nombre de véhicules qui monte progressivement et les alertes ; recherche dans tous les espaces ; échéances à surveiller ; derniers véhicules ajoutés.
- Dans chaque espace, nouvelle barre du haut : bouton « Accueil », nom de l'espace, onglets en pastilles (avec le nombre d'alertes), puis Enregistrer, Importer, Exporter et Paramètres.
- Onglet Véhicules : bascule « Cartes / Tableau ». La vue Cartes affiche un logo de marque, le n° de parc, le modèle, l'état du contrôle technique, les caractéristiques et les options ; un clic ouvre le véhicule dans le tableau pour le modifier. Les filtres passent dans un panneau à gauche ; « Doublons… » et « Récupérer depuis le site » rejoignent la barre d'outils.
- Le choix du thème clair ou sombre est maintenant dans Paramètres (Apparence) ; les boutons Sauvegarder maintenant et Restaurer y sont aussi.
- Animations : apparition décalée des cartes, survol avec légère élévation et ombre, onglets et bascule animés, compteurs, fondu entre les écrans.

## 0.17.1 - 7 décembre 2026
- Filtres : un choix « Aucun » est ajouté aux options à cases à cocher (billettique, atelier, SAEIV). Il sélectionne les véhicules qui n'ont aucune option de ce groupe, par exemple ceux sans billettique ; il s'exclut avec les autres choix du même groupe.

## 0.17.0 - 7 décembre 2026
- Filtres sur le tableau des véhicules (les trois espaces) : bouton « Filtres » à côté de la recherche. On filtre par marque, carburant, catégorie, statut, contrôle technique (échu, dans les 30 jours, non renseigné), nombre de places (de… à…) et par option : usine (agenouillement, climatisation, portes, etc.), atelier, SAEIV, girouettes, billettique, personnalisation. Chaque choix affiche le nombre de véhicules concernés.
- Plusieurs choix d'une même catégorie s'additionnent (Iveco ou MAN) ; les cases à cocher d'options exigent toutes les options cochées (Wifi et radio FM) ; les filtres de catégories différentes se combinent.
- Les filtres actifs s'affichent sous la barre, chacun retirable d'un clic, avec « Tout effacer » ; le compteur indique « 3 ligne(s) sur 36 ».
- La recherche texte cherche aussi dans les options des véhicules.

## 0.16.0 - 7 décembre 2026
- Fusion des doublons : nouveau bouton « Fusionner les doublons… » dans chaque espace. Le logiciel repère les véhicules en double (même n° de parc, ou « 723 » et « 723 Solaris Tjrs en panne ») et ouvre une fenêtre de confirmation : on coche les couples à rassembler et on choisit le n° de parc à garder. Le véhicule le plus ancien est conservé et complété par l'autre (marque, modèle, places, portes, options, kilométrage et CT les plus récents, notes réunies) ; ses entretiens, pleins, pannes et documents sont rattachés au véhicule conservé. Deux véhicules de marques différentes ne sont jamais proposés.
- Cette fenêtre s'ouvre aussi toute seule après un import ou une récupération depuis Transport Manager quand des doublons sont détectés.

## 0.15.1 - 7 décembre 2026
- Récupération Transport Manager : un véhicule dont le libellé du site est long (« 723 Solaris Tjrs en panne », « 344 … ») est maintenant reconnu quand le logiciel ne contient que « 723 » ou « 344 », au lieu d'être ajouté en double sans mise à jour. La correspondance par début de libellé n'est utilisée que si elle est unique.

## 0.15.0 - 7 décembre 2026
- Transport Manager : la récupération depuis le site lit maintenant toutes les options de chaque fiche : options d'usine, d'atelier, SAEIV, girouettes (type d'affichage), billettique et personnalisation (siège, revêtement et couleur, sol et couleur, barres de maintien), ainsi que le nombre de places (« Nb places ») et le nombre de portes. Pour un véhicule déjà présent, ses options sont remplacées par celles du site.
- Ajout de « Valideurs hybride » dans la billettique.

## 0.14.0 - 7 décembre 2026
- Transport Manager : nouveau bouton « Récupérer depuis Transport Manager… ». Il ouvre le site dans une fenêtre intégrée : vous vous connectez vous-même (mot de passe, captcha), ouvrez la liste des véhicules et cliquez sur le bouton bleu. Parcora lit alors chaque fiche, puis revient avec les véhicules : n° de parc, marque, modèle, carburant, kilométrage, CT, places, portes et type de portes. Les véhicules déjà présents (même n° de parc) sont mis à jour. Les pages lues sont conservées dans le dossier `tm-import` des données.
- Nécessite Microsoft Edge WebView2 (présent par défaut sous Windows 10/11).

## 0.13.0 - 7 décembre 2026
- Transport Manager : « Importer » accepte maintenant la page « Liste des véhicules » du site Transport Manager enregistrée depuis le navigateur (fichier .htm). Le logiciel lit le tableau (n° de parc, marque, modèle, énergie, kilométrage, prochain CT, statut) et déduit la catégorie du catalogue ; les n° de parc déjà présents sont ignorés.

## 0.12.2 - 7 décembre 2026
- Options d'usine : le champ « Portes » propose maintenant 2, 3 ou 4 portes, électriques ou pneumatiques.

## 0.12.1 - 7 décembre 2026
- Transport Manager : dans l'assistant d'ajout, la catégorie ne propose plus que des types de bus (bus urbain, articulé, midibus, autocar) ; plus de véhicule de service ni d'« Autre ».

## 0.12.0 - 7 décembre 2026
- Transport Manager : « Ajouter un véhicule » ouvre le même assistant en grande fenêtre : n° de parc, marque (grille à logos, catalogue des constructeurs de bus et autocars), modèle (la catégorie bus urbain / autocar / midibus est déduite du modèle), caractéristiques (places, portes, carburant, date limite du contrôle technique), options (même formulaire que la fenêtre « Options »), observation. Le n° de parc déjà utilisé est signalé.
- Les logos de marques s'affichent dans des tuiles carrées arrondies (le logo garde sa forme) dans les deux assistants ; 97 marques ont leur logo, les autres une tuile aux initiales.

## 0.11.1 - 7 décembre 2026
- Assistant d'ajout de véhicule : catalogue élargi aux utilitaires et poids lourds (MAN, DAF, Scania, Renault Trucks, Iveco, Mercedes, Isuzu, Fuso, Hino, Maxus, LDV, DFSK, Foton, JAC, Tata, Ram, GMC, Freightliner, Kenworth, Peterbilt, Mack, etc.) et nouveaux modèles d'utilitaires pour les marques déjà présentes (Ford, Fiat, Citroën, Peugeot, Renault, Opel, Volkswagen, Toyota, Nissan, Hyundai, Kia…). Le catalogue compte 138 marques.
- Logos : 95 marques ont maintenant leur logo (Kawasaki, Triumph, Piaggio, Aprilia, MAN, DAF, Scania, Ram, GMC, Lada, etc.). Les autres gardent une pastille aux initiales.

## 0.11.0 - 7 décembre 2026
- Véhicules personnels : « Ajouter un véhicule » ouvre un assistant en grande fenêtre : nom, puis marque (grille avec logos, recherche et filtres Voitures / Motos / Utilitaires), puis modèle, puis immatriculation, VIN, année, kilométrage, énergie, statut et notes. La catégorie est déduite automatiquement du modèle.
- Catalogue de 97 marques et de centaines de modèles (voitures, motos et scooters, utilitaires) ; saisie libre possible pour une marque ou un modèle absent.
- Vrais logos pour 71 marques (intégrés au programme) ; les autres affichent une pastille aux initiales. Vous pouvez en ajouter en déposant `<marque>.png` (en minuscules, sans espace) dans le dossier `logos-marques` des données.

## 0.10.1 - 7 décembre 2026
- Documents : « Consulter » ouvre le PDF (ou l'image) dans une fenêtre séparée de l'application, redimensionnable et déplaçable (pages, zoom, téléchargement, ouverture avec Windows). Elle se ferme avec sa croix.

## 0.10.0 - 7 décembre 2026
- Véhicules personnels : la colonne « Propriétaire » et l'onglet « Propriétaires » sont supprimés ; le reste du tableau est conservé.
- Documents : un PDF (ou une image) joint se consulte directement sous le tableau (pages, zoom), se télécharge en un clic (« Télécharger ») ou s'ouvre avec Windows.
- Échéances : l'onglet est supprimé pour les véhicules personnels ; les échéances s'affichent uniquement en notification (accueil et rappels Windows), comme les contrôles techniques de Transport Manager.
- Interventions : l'onglet est supprimé ; tout est regroupé dans « Plan d'entretien » (entretien, périodicité, dernière fois, km, coût, atelier). Vos interventions existantes sont déplacées automatiquement dans le plan d'entretien, sans perte.
- Le tableau de bord ne change pas (les coûts d'entretien du plan d'entretien y sont comptés comme avant).
- Exports Excel et PDF adaptés (plus de propriétaire, d'interventions ni d'échéances pour les véhicules personnels).

## 0.9.2 - 2 décembre 2026
- Relecture complète du code et corrections :
  - Démarrage : si le dossier de données est inaccessible, Parcora ne se ferme plus brutalement ; il travaille dans un dossier temporaire.
  - Options d'un véhicule : la fenêtre se ferme si une ligne est ajoutée ou supprimée pendant qu'elle est ouverte (évite de modifier le mauvais véhicule).
- Vérifications : 21 tests automatiques, analyse statique du code, contrôle visuel des écrans.

## 0.9.1 - 2 décembre 2026
- Menus déroulants avec images (options Transport Manager) : un clic sur l'image valide le choix, comme un clic sur le texte. Même chose pour les cases à cocher des options d'atelier, SAEIV et billettique.

## 0.9.0 - 2 décembre 2026
- Transport Manager : bouton « Options… » sur chaque véhicule avec toutes les options du jeu et leurs images : Option d'usine (agenouillement, UFR, plateforme manuelle ou électrique, climatisation, ventilation renforcée…), Option d'atelier, Option SAEIV, Girouettes (type d'affichage et texte pour l'avant, le côté et l'arrière), Billettiques (oblitérateur, valideurs magnétique et à puce) et Personnalisation (sièges, tissus 1 à 8 et cuir avec leurs couleurs, sols PVC 1, PVC 2 et parquet, barres de maintien).
- Chaque choix s'affiche avec l'image du jeu et son nom, avec recherche comme pour les marques.
- Les options sont enregistrées avec le véhicule et reprises dans l'export Excel et la fiche PDF.

## 0.8.0 - 2 décembre 2026
- Transport Manager : nouvelle colonne « Date limite CT » (contrôle technique) dans le tableau des véhicules.
- Alertes : un contrôle technique proche ou dépassé apparaît dans l'accueil, l'onglet Tableau de bord/alertes, les notifications Windows et les exports.
- Import Excel/CSV : la colonne « DL CT » est maintenant lue (dates Excel comprises).

## 0.7.0 - 2 décembre 2026
- Écran de chargement au démarrage : logo, indicateur qui tourne, texte « Chargement… » avec les étapes (données, sauvegarde de sécurité, rappels, échéances) et barre de progression, puis l'accueil apparaît en fondu.
- Animations : fondu à chaque changement d'écran et d'onglet, cartes de l'accueil qui s'illuminent au survol, barres du tableau de bord qui se remplissent progressivement.

## 0.6.0 - 2 décembre 2026
- Recherche instantanée dans tous les tableaux (véhicules, documents, entretien, interventions, carburant, pannes, propriétaires).
- Suppression d'une ligne : confirmation demandée (la suppression d'un véhicule supprime aussi ses documents, interventions, pleins et pannes).
- Nouvelles lignes : le premier véhicule est présélectionné.
- Correction : « Accueil » ne quitte plus l'espace si l'enregistrement échoue (vous ne perdez plus vos saisies, l'erreur s'affiche).
- Correction : l'échec d'un réglage Windows (démarrage, rappels) n'empêche plus d'enregistrer les autres paramètres.
- Restauration : vos données actuelles sont sauvegardées automatiquement avant d'être remplacées.
- Import : les n° de parc déjà présents sont ignorés (plus de doublons en important deux fois le même fichier).
- Transport Manager : tableau de bord adapté (places totales, répartition par carburant, marque et modèle), exports Excel/PDF alignés sur les nouvelles colonnes.

## 0.5.0 - 2 décembre 2026
- Transport Manager : le tableau des véhicules reprend exactement vos colonnes : N° de parc, Marque, Modèle, Places, Portes, Carburant, Observation (le contrôle technique n'y figure plus).
- Import Excel/CSV adapté à votre fichier « TM Fil blue » : colonnes reconnues automatiquement, « DL CT » ignoré, « Colonne 1 » lue comme Observation, « Gaz » reconnu comme GNV, lignes vides ignorées.
- Les données existantes sont conservées (la colonne « Portes » est ajoutée automatiquement).

## 0.4.0 - 2 décembre 2026
- Rappels Windows : notification même quand Parcora est fermé (tâche planifiée quotidienne + ouverture de session), à activer dans Paramètres avec l'heure souhaitée.
- Import Excel (.xlsx, .xls, .ods) en plus du CSV, avec la même fenêtre d'aperçu.
- Exports : classeur Excel de tout l'espace, rapport PDF de l'espace, fiche PDF d'un véhicule (menu « Exporter »).
- Pièces jointes : « Joindre… » copie le fichier dans le dossier de données de Parcora (pieces-jointes) ; elles sont incluses dans les sauvegardes et restaurées avec elles.
- Installateur Parcora-Setup-X.Y.Z.exe (installation sans droits administrateur, raccourcis, désinstallation propre), publié avec chaque release.

## 0.3.0 - 2 décembre 2026
- Le logiciel est entièrement réécrit en Rust (interface egui, SQLite). Un seul `Parcora.exe` autonome, plus léger et plus rapide au démarrage.
- Toutes les fonctions de la 0.2.0 sont conservées : trois espaces, échéances, tableau de bord, import CSV, sauvegardes, thèmes, démarrage avec Windows, mises à jour automatiques.
- Vos données sont reprises telles quelles (mêmes fichiers dans %APPDATA%\Parcora). La mise à jour depuis la 0.2.0 se fait depuis Paramètres.
- Marques et modèles : la recherche porte maintenant sur n'importe quelle partie du nom (taper « 337 » retrouve « GX 337 »), avec saisie libre possible.
- Le thème sombre est complet (listes déroulantes, champs de saisie et sélecteurs compris).

## 0.2.0 - 2 décembre 2026
- Paramètres : option « Lancer Parcora au démarrage de Windows ».
- Paramètres : section « Mises à jour » (version installée, recherche manuelle, installation en un clic, téléchargement vérifié par somme de contrôle).
- Recherche automatique des mises à jour au démarrage (désactivable), avec installation automatique en option. Les données sont conservées.
- Remarque : la 0.2.0 doit être installée à la main une première fois ; les versions suivantes pourront s'installer depuis Parcora.

## 0.1.1 - 2 décembre 2026
- Correction : le thème sombre s'applique maintenant à toute l'interface (fenêtres, vues, onglets).
- Transport Manager et Transport de voyageurs : la colonne « Nom » est retirée ; le véhicule est identifié par n° de parc, marque, modèle et immatriculation.
- Marque et modèle : listes de propositions (bus urbains, articulés, midibus, autocars, véhicules de service) avec saisie libre possible ; les modèles dépendent de la marque et de la catégorie. Espace Véhicules personnels inchangé.

## 0.1.0 - 2 décembre 2026
- Première version : écran d'accueil, trois espaces (Transport Manager, véhicules personnels, transport de voyageurs).
- Véhicules, documents et échéances, plan d'entretien, interventions, carburant, pannes, tableau de bord.
- Import CSV, thème clair/sombre, sauvegarde et restauration, sauvegarde automatique quotidienne.
