# Tulpa Field : installation et visite

**Tulpa Field** est l’IDE Tulpa pour Android et iOS. Il exécute tout le runtime Tulpa sur le téléphone, hors ligne : l’interpréteur et la VM bytecode, les unités, les contrats, les machines à états, les signaux et règles temporelles, et les bibliothèques `std/`. Il apporte trois choses que l’ordinateur ne peut pas offrir : les capteurs du téléphone comme appareil programmable, la physique MuJoCo avec une vue 3D dans votre poche, et un éditeur pensé pour le tactile.

## Installation

### Android

1. Sur votre téléphone, téléchargez l’APK depuis la [page Tulpa Field](../android.html) ou depuis la [liste des versions](https://github.com/LoQiseaking69/Tulpa/releases?q=field).
2. Ouvrez-le. Android demande une fois d’autoriser les installations depuis votre navigateur ou gestionnaire de fichiers.
3. Installez, puis ouvrez **Tulpa Field**. Les versions suivantes s’installent par-dessus.

Les versions sont signées par HermiTech LLC. Pour vérifier un téléchargement, comparez l’empreinte du certificat (`apksigner verify --print-certs TulpaField-*.apk`) avec :

⟦CODE 0⟧

**Prérequis :** Android 8.0 (API 26) ou plus récent, arm64 / armv7 / x86_64, OpenGL ES 3.0.

### iPhone et iPad

Chaque version contient aussi `TulpaField-<version>.ipa`. Aucun compte Apple Developer n’est nécessaire : l’IPA est signé ad hoc, et un outil d’installation hors App Store le re-signe avec votre identifiant Apple gratuit.

1. Installez [AltStore](https://altstore.io) ou [SideStore](https://sidestore.io), ou utilisez [Sideloadly](https://sideloadly.io) sur un ordinateur.
2. Dans AltStore/SideStore, ajoutez la source `https://github.com/LoQiseaking69/Tulpa/releases/download/field-v<version>/altstore-source.json`, ou ouvrez l’IPA téléchargé dans l’app. Dans Sideloadly, glissez l’IPA et connectez-vous.
3. Faites confiance à votre identifiant Apple dans Réglages › Général › VPN et gestion de l’appareil, et activez le mode développeur quand iOS le demande.

Apple limite les identifiants gratuits à 3 apps installées hors App Store, et la signature dure 7 jours ; AltStore et SideStore la renouvellent en arrière-plan. TrollStore installe l’IPA de façon permanente sur les versions d’iOS qu’il prend en charge. **Prérequis :** iOS 16 ou plus récent, arm64, Metal. Détails et compilation depuis les sources : [ios/README.md](https://github.com/LoQiseaking69/Tulpa/blob/main/ios/README.md).

## Les onglets

| Onglet | Rôle |
|-----|--------------|
| **Home** | la page d’accueil : reprendre le dernier fichier, démarrages rapides, projets récents |
| **Code** | l’éditeur |
| **Run** | console, graphiques et cadrans en direct, entrée du programme, arrêt |
| **Sim** | la vue 3D MuJoCo et la co-simulation |
| **REPL** | une session Tulpa interactive |
| **Learn** | la bibliothèque d’exemples et le guide intégré |

Le bouton grille de la barre supérieure ouvre les instruments : **Sensors**, **Machines**, **Verify & tests**, **Bytecode** et **Settings**.

## L’éditeur

- Coloration syntaxique, diagnostics en direct (soulignement rouge et marques dans la marge), et un compteur ⚠ qui liste chaque problème.
- Bandeau de complétion au-dessus du clavier : mots-clés, vos propres noms et membres `module::` (tapez `phone::` pour voir tous les capteurs).
- Inspecter, aller à la définition, plan, rechercher/remplacer, annuler/rétablir.
- Une rangée de touches avec `{ } ( ) [ ] => : " . |`, les flèches, Tab et des touches d’unités (`[m]`, `[s]`, `[deg]` ; appui long pour la palette complète).
- Indentation automatique et appariement des parenthèses. Les fichiers s’enregistrent automatiquement à l’exécution ou au changement d’écran.

## Exécution, graphiques et cadrans

Les programmes tournent dans leur propre thread à grande pile ; **Stop** interrompt proprement les boucles, `sleep` et `every!`. La console transforme les erreurs en liens vers la ligne fautive. `tlm::plot` trace des graphiques en direct, `phone::gauge` affiche de grandes mesures à l’écran, `tlm::event` marque la chronologie, et `tlm::artifact` propose les fichiers produits (un CSV, un chronogramme VCD) au partage. **Virtual time** exécute la logique temporelle sur une horloge simulée.

## Simulation 3D et co-simulation

MuJoCo tourne sur l’appareil. L’onglet **Sim** affiche le modèle chargé en 3D (glisser pour orbiter, deux doigts pour déplacer, pincer pour zoomer, double-toucher pour cadrer), le fait tourner librement, le réinitialise et le pousse. Les programmes qui appellent `cosim::connect()` le pilotent en lock-step. Voir [Simulation 3D et co-simulation](android-sim.html) pour les détails.

## Votre téléphone comme appareil

Le module `phone::` lit l’accéléromètre, le gyroscope, le magnétomètre, l’orientation, la lumière, le baromètre, la proximité, la batterie, les pas et le GPS sous forme de grandeurs aux unités vérifiées, et pilote la vibration, la lampe, la synthèse vocale, les tonalités, les messages et les notifications. Voir [le module phone::](android-phone.html).

## Machines, vérification et REPL

- **Machines** dessine chaque `machine` du fichier ouvert sous forme de graphe d’états. Touchez un état pour y aller ; copiez le diagramme en Mermaid.
- **Verify & tests** soumet au fuzzing chaque fonction dotée d’une clause `ensure` ou d’un type de retour, réduit les échecs à un contre-exemple minimal rejouable dans le REPL, et exécute les blocs `define_test!`.
- **REPL** garde une session ouverte, avec historique, *load file*, interruption et réinitialisation.

## Apprendre

La **Library** contient 37 exemples exécutables : ceux du langage (dont la démo du SDK des pilotes, la mission d’autonomie, la flotte Tulpa Link et le rover simulé), 16 écrits pour le téléphone (dont *Your phone as an Imu*, qui implémente l’interface `Imu` de `std/driver` sur les capteurs du téléphone), et deux projets de co-simulation (un chariot-pendule et l’humanoïde Morty Mk II complet, qui marche), plus une visite pas à pas de `std/walker`. Le **Guide** contient des chapitres sur chaque partie de l’app ainsi que la référence complète du langage ; chaque bloc de code Tulpa y a un bouton **Run**.

## Projets et partage

Les projets sont des dossiers dans le stockage de l’app. Démarrez-en un depuis un modèle ou depuis n’importe quel exemple, ouvrez les fichiers `.rav` partagés depuis d’autres apps (ils arrivent dans **Inbox**), et partagez un fichier ou un projet entier en `.zip`.
