# Référence de la CLI

Tout dans Tulpa passe par un seul binaire, `tulpa`. Sans argument, il démarre le REPL.

## Commandes

| Commande | Rôle |
|---|---|
| `tulpa <file> [args...]` | Exécute un programme. Les arguments supplémentaires sont disponibles via `ARGS`. `tulpa run <file>` est équivalent. |
| `tulpa repl` | Invite interactive (aussi le comportement par défaut sans fichier). Commandes : `:log`, `:reset`, `:quit`. |
| `tulpa test <file>...` | Exécute les blocs `define_test!`. |
| `tulpa check <file>...` | Analyse seulement et signale les erreurs de syntaxe. |
| `tulpa ast <file>` | Affiche l’arbre syntaxique analysé. |
| `tulpa verify [--trials=N] <file>...` | Soumet au fuzzing chaque fonction sous contrat face à ses propres `require` / `ensure`. |
| `tulpa prove [--strict] [--json] [--trials=N] <file>...` | Prouve statiquement, pour toute entrée, les clauses `ensure`, les assertions, les invariants de structures et de boucles, les préconditions d’appel et les diviseurs non nuls ; teste ce qui reste ouvert et affiche les contre-exemples. Code de sortie 1 si quelque chose est réfuté (`--strict` : ou non prouvé). Voir [Prouver la sûreté](safety.html). |
| `tulpa graph <file>...` | Affiche le code Mermaid `stateDiagram-v2` de chaque `machine`. |
| `tulpa bytecode <file>` | Montre le bytecode de la VM généré pour chaque fonction éligible. |
| `tulpa emit-llvm <file> [--target T] [-o out.ll]` | Affiche l’IR LLVM d’un programme. |
| `tulpa build <file> [--target T] [-o out] [--exe] [--shared] [--sim] [--dynamic] [--link-identity KEY] [-O0..3]` | Compile en natif. Produit un fichier objet et un en-tête C, un exécutable autonome (`--exe`, pour les cibles `sim` et `linux` ; repli sur un paquet si le programme n’est pas entièrement natif), ou une bibliothèque partagée. Pour une cible microcontrôleur, un programme hors du sous-ensemble statique est compilé sur la VM Tulpa pour firmware ; `--dynamic` force la VM sur toute cible. `--link-identity` intègre une identité Tulpa Link à l’image pour les nœuds Link chiffrés. Nécessite clang 14+. Voir [Cibles natives et embarquées](embedded.html). |
| `tulpa targets` | Liste les cibles natives : `sim`, `linux`, `rp2040`, `esp32`, `esp32s2`, `esp32s3`, `esp32c3`, `esp32c6`, `cortex-m0`, `cortex-m4f`, `riscv32`. |
| `tulpa new <dir> --board B` | Crée un projet firmware pour une carte (Pico SDK, ESP-IDF ou Makefile Linux). |
| `tulpa runtime <dir> [--target T]` | Écrit le runtime C et le portage HAL, pour votre propre système de build. |
| `tulpa bundle <file> [-o out] [--hw] [--runtime BIN]` | Produit un exécutable autonome contenant le runtime, le programme et ses imports : tout le langage, rien à installer. `--runtime` accepte un binaire Tulpa compilé pour une autre machine. |
| `tulpa deploy [dir] [--port P] [--host user@host] [--dry-run] [--no-flash] [--force]` | Pour un projet `tulpa new` : prouver, vérifier sur le simulateur, compiler avec le SDK de la carte, flasher. Voir [Simulation et vérification](simulation.html). |
| `tulpa link graph [--domain N]` / `tulpa link echo <topic>` | Liste les nœuds, topics et services d’un réseau Tulpa Link actif, ou affiche les messages d’un topic. Voir [Tulpa Link](link.html). |
| `tulpa link bridge <serial-port> [--baud N] [--domain N]` | Relie au domaine UDP un microcontrôleur dont le nœud utilise le transport `"uart"` (Linux). |
| `tulpa link id \| trust <key> \| revoke <key> \| rotate` | Gère l’identité Tulpa Link de cette machine et les clés en lesquelles elle a confiance. Voir [Tulpa Link](link.html). |
| `tulpa pkg init \| add \| remove \| install \| update \| publish \| search \| info \| verify \| audit ...` | Paquets : résolution semver, `tulpa.lock`, versions signées, builds natifs par plateforme (`install --platform os-arch`). Voir [Paquets](packages.html). |
| `tulpa registry serve [--root DIR] [--port N] [--tls-cert C --tls-key K]` | Lance un registre de paquets (HTTP ou TLS 1.3). |
| `tulpa lsp` | Serveur de langage sur stdio, pour les éditeurs. |

## Options

| Option | Effet |
|---|---|
| `--sim` | Utilise le simulateur d’appareils en mémoire (par défaut). |
| `--hw` | Utilise le vrai matériel Linux : GPIO via gpiochip / sysfs, `/dev/i2c-*`, `/dev/spidev*`, TTY, SocketCAN, `hci0`. Équivaut à `TULPA_BACKEND=linux`. |
| `--trace` | Journalise sur stderr chaque appel d’appareil et son résultat. |
| `--record F` | Enregistre tout le trafic des appareils, horodaté, dans le fichier bande `F`. |
| `--replay F` | Répond aux appels d’appareils depuis la bande `F` et échoue à la première divergence. |
| `--virtual-time` | Horloge simulée : `sleep` et les ticks `every!` avancent instantanément. Sert à tester les règles temporelles. |
| `--no-vm` | Exécute tout sur l’interpréteur par parcours d’arbre (sans niveau bytecode). Équivaut à `TULPA_NO_VM=1`. |
| `-V`, `--version` | Affiche la version. |
| `-h`, `--help` | Affiche l’aide. |

## Codes de sortie

| Code | Signification |
|---|---|
| `0` | OK |
| `1` | Tests échoués |
| `2` | Erreur d’utilisation |
| `65` | Erreur de syntaxe |
| `70` | Erreur d’exécution |

## Variables d’environnement

| Variable | Utilisée par | Rôle |
|---|---|---|
| `TULPA_BACKEND` | `tulpa` | `linux` sélectionne le backend matériel, comme `--hw`. |
| `TULPA_NO_VM` | `tulpa` | `1` désactive la VM bytecode. |
| `TULPA_PATH` | `tulpa`, .RAV IDE | Chemin de recherche de bibliothèques supplémentaire pour `import`. |
| `TULPA_TELEMETRY` | `tlm::` | `1` fait émettre aux appels `tlm::*` des lignes `@@tlm {json}`. Définie par .RAV IDE. |
| `TULPA_COSIM` | `cosim::connect()` | Adresse du serveur de co-simulation. Définie par .RAV IDE. |
| `TULPA_BIN` | .RAV IDE | Chemin du binaire `tulpa` à utiliser. |
| `TULPA_LINK_IDENTITY` | `tulpa build` | Un fichier de clé Tulpa Link à intégrer au firmware, comme `--link-identity` (pour les builds pilotés par CMake). |
| `TULPA_PKG_PLATFORM` | `tulpa pkg install` | Le `<os>-<arch>` pour lequel installer les builds natifs des paquets, comme `--platform`. |
| `TULPA_CLANG` | `tulpa build` | Le binaire clang à utiliser. Les builds ESP32, S2 et S3 nécessitent le clang d’Espressif, trouvé automatiquement dans `~/.espressif`. |
| `TULPA_LINK` | `std/link` | Transport par défaut des nœuds : `sim` ou `udp`. |
| `TULPA_GPIOCHIP` | cible native `linux` | Le périphérique gpiochip à utiliser (par défaut `/dev/gpiochip0`). |

## Recettes

⟦CODE 0⟧
