# Projets et configurations d’exécution

Un projet .RAV IDE est un dossier. S’il contient un `ravide.json`, .RAV IDE y lit le nom du projet, son modèle de simulation, son fichier d’entrée et ses configurations d’exécution. Sans ce fichier, le dossier s’ouvre quand même et vous pouvez exécuter le fichier courant. Les projets créés avant le changement de nom gardent leur `hermisim.json` ; .RAV IDE et Tulpa Field lisent l’un ou l’autre nom.

## `ravide.json`

Voici le fichier fourni avec le projet Morty (abrégé) :

⟦CODE 0⟧

### Champs du projet

| Champ | Obligatoire | Signification |
|---|---|---|
| `name` | non | Nom affiché dans l’explorateur et le titre de la fenêtre. Par défaut, le nom du dossier. |
| `description` | non | Texte libre. |
| `model` | non | Modèle XML MuJoCo, relatif au dossier du projet. Chargé à l’ouverture du projet et utilisé par les configurations `cosim`. |
| `entry` | non | Fichier ouvert dans l’éditeur à l’ouverture du projet. |
| `run_configurations` | non | Liste des configurations d’exécution (ci-dessous). |

### Champs d’une configuration d’exécution

| Champ | Par défaut | Signification |
|---|---|---|
| `name` | — | Libellé dans la liste des cibles et le menu **Run ▸ Configurations**. |
| `kind` | `run` | L’un des types ci-dessous. |
| `file` | — | Fichier Tulpa, relatif au dossier du projet. |
| `args` | `[]` | Arguments supplémentaires du programme, disponibles via `ARGS`. |
| `realtime` | `1.0` | Pour `cosim` : `0` va aussi vite que possible, `1` est le temps réel, `2` est 2×, etc. Règle le curseur de vitesse. |
| `target` | `rp2040` | Pour `firmware` : la cible native (`tulpa targets` les liste), par exemple `esp32c3`. .RAV IDE 2.1+. |

Le répertoire de travail est le dossier du projet.

### Types

| Type | Exécute |
|---|---|
| `run` | `tulpa <file> [args]` |
| `test` | `tulpa test <file>` |
| `verify` | `tulpa verify <file>` |
| `check` | `tulpa check <file>` |
| `bytecode` | `tulpa bytecode <file>` |
| `build` | `tulpa build <file> -o <file>.o` |
| `native` | `tulpa build <file> --target sim --exe -o <file>-native`, puis l’exécute avec `[args]` (Tulpa 3.3+) |
| `prove` | `tulpa prove [args] <file>` |
| `bundle` | `tulpa bundle <file> -o <file>-app` |
| `deploy` | `tulpa deploy <folder of file> [args]`, par exemple `"args": ["--dry-run"]` |
| `firmware` | `tulpa build <file> --target <target> -o <file>-<target>.o`, où `target` est un champ de la configuration (par défaut `rp2040`) |
| `vm` | `tulpa build <file> --target sim --exe --dynamic -o <file>-vm`, puis l’exécute : le programme sur la VM Tulpa pour firmware. .RAV IDE 2.3+ |
| `cosim` | Charge `model`, démarre un serveur de co-simulation, définit `TULPA_COSIM`, puis exécute `tulpa <file> [args]`. |

> [!TIP]
> Gardez une configuration `cosim` avec `realtime: 0` pour l’entraînement ou les expériences par lots, et une autre à `1.0` pour regarder le robot. Les deux peuvent viser le même fichier avec des `args` différents.

## Organisation suggérée

⟦CODE 1⟧

`import` se résout d’abord par rapport au fichier qui importe, puis via le chemin de recherche des bibliothèques, qui inclut le `std/` de la chaîne d’outils et tout ce qui se trouve dans `TULPA_PATH`.
