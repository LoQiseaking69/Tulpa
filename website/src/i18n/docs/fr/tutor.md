# TulpaTutor

TulpaTutor est le cours interactif de Tulpa. Il exécute **Tulpa 3.5 compilé en WebAssembly**, avec le même interpréteur, la même VM bytecode, les mêmes unités, contrats, machines à états, signaux, bus matériel simulé et bibliothèque `std/` que la chaîne d’outils de bureau. Il n’y a pas de serveur : votre code tourne sur votre appareil.

Il est disponible en [app web](https://loqiseaking69.github.io/TulpaTutor/), en APK Android et en IPA iOS. Voir la [page des téléchargements](../download.html#tutor).

![Accueil de TulpaTutor](../assets/img/tutor/home.webp)

## Le cours

Dix modules et 60 leçons vous mènent de `print` aux robots autonomes :

| Module | Leçons |
|---|---|
| Premiers pas | Bienvenue, valeurs, variables, premières unités, lire les erreurs, flux de travail |
| Syntaxe et bases | Nombres, chaînes, booléens, opérations bit à bit, expressions, formatage |
| Types et structures de données | Listes, dictionnaires, intervalles, les unités en profondeur, annotations, octets |
| Fonctions et modules | Fonctions, arguments nommés et pipes, fermetures, contrats, récursion, modules |
| Contrôle de flux et logique | Branchements, boucles `while` et `for`, `match`, erreurs, machines à états |
| Fonctionnalités avancées | Macros, signaux, règles `when`, moniteurs `always`, vérification, machines avancées |
| Orienté objet | Structures, méthodes, invariants, opérateurs, interfaces, composition |
| Concurrence et asynchrone | Tâches, pipelines, temps, `every!`, règles temporelles, Tulpa Link |
| Matériel et embarqué | GPIO, I2C, SPI et UART, PWM et servos, PID, pilotes |
| Robotique et simulation | Cinématique, filtrage, arbres de comportement, planification, mondes physiques, un rover en projet final |

Les leçons contiennent 306 extraits exécutables et modifiables, 60 exercices et 122 questions de quiz. Un exercice est vérifié en exécutant votre programme : il doit produire la sortie attendue et passer des vérifications cachées.

> [!NOTE]
> Le cours est validé en CI. Avant chaque version, chaque extrait et chaque solution d’exercice sont exécutés avec le runtime, et le code de départ de chaque exercice est contrôlé pour s’assurer qu’il ne passe pas déjà.

## Au-delà des leçons

- **Entraînement** : révision espacée, exercices de code tirés des leçons terminées et manches éclair chronométrées.
- **Défis** : 14 problèmes indépendants, du facile au difficile, avec tests cachés.
- **Explorer** : un éditeur avec diagnostics et complétion en direct, un REPL, des diagrammes de machines à états, du fuzzing de contrats, un lanceur `define_test!`, des programmes d’exemple et une référence du langage consultable.
- **Certification de maîtrise** : 20 questions tirées d’une banque de 32 et 3 programmes finaux vérifiés par le runtime, avec un certificat à enregistrer en image.
- **Progression** : XP et niveaux, séries, détail des compétences et 14 succès.

## Installation

| Plateforme | Comment |
|---|---|
| Web | Ouvrez l’[app web](https://loqiseaking69.github.io/TulpaTutor/). Elle fonctionne hors ligne une fois chargée. |
| Android | Installez `TulpaTutor-<version>.apk` (Android 8.0+). |
| iPhone et iPad | Installez `TulpaTutor-<version>.ipa` avec AltStore, SideStore ou Sideloadly (iOS 15+). |
| Auto-hébergé | Décompressez `TulpaTutor-web-<version>.zip` sur n’importe quel serveur de fichiers statiques. |

Le code source, les instructions de build et le format des leçons se trouvent dans le [dépôt TulpaTutor](https://github.com/LoQiseaking69/TulpaTutor).
