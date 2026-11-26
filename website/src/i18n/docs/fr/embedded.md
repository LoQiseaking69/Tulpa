# Cibles natives et embarquées

`tulpa build` compile un programme Tulpa entier en code natif via LLVM. Depuis la 3.3, cela couvre une grande partie du langage :

- les structures (avec invariants) ;
- les appareils ;
- les machines à états ;
- les moniteurs `always` ;
- les boucles `every!` ;
- le code de premier niveau.

La sortie peut être un exécutable autonome pour Linux ou le simulateur, ou un fichier objet pour le firmware d’un microcontrôleur.

⟦CODE 0⟧

## Cibles

| Cible | Puce / plateforme | Chaîne d’outils pour l’édition de liens finale |
|---|---|---|
| `sim` | hôte, appareils simulés, horloge virtuelle | clang (intégré) |
| `linux` | hôte, gpiochip v2, i2c-dev, spidev, termios, PWM sysfs | clang (intégré) |
| `rp2040` | Raspberry Pi Pico (Cortex-M0+) | Pico SDK 2.x |
| `esp32c3`, `esp32c6` | ESP32-C3/C6 (RISC-V) | ESP-IDF 5.x |
| `esp32`, `esp32s2`, `esp32s3` | ESP32 / S2 / S3 (Xtensa) | ESP-IDF 5.x, plus le clang d’Espressif |
| `cortex-m0`, `cortex-m4f`, `riscv32` | générique | votre propre code de démarrage et votre HAL |

Pour l’ESP32, le S2 et le S3, Tulpa a besoin du clang d’Espressif, car le LLVM officiel n’a pas de `-mcpu=esp32`. Installez-le avec `python $IDF_PATH/tools/idf_tools.py install esp-clang`. `tulpa` le cherche dans `~/.espressif/tools/esp-clang` et `$IDF_TOOLS_PATH`, ou vous pouvez définir `TULPA_CLANG`.

Les builds embarqués utilisent par défaut `-Os -ffunction-sections`. Passez `-O0` à `-O3` pour changer cela.

## Ce qui se compile nativement

**Valeurs**
- `int`, `float`, `bool`, et les grandeurs avec unités (stockées en doubles SI ; les dimensions sont vérifiées à la compilation)
- les littéraux et paramètres `str`
- les tableaux de taille fixe (avec vérification des bornes, les indices négatifs comptant depuis la fin)

**Structures**
- champs
- valeurs par défaut pouvant faire référence à des champs précédents
- méthodes et méthodes statiques
- invariants, vérifiés après la construction, les appels de méthodes et les écritures de champs
- `struct S impl Interface`
- paramètres typés par une interface

**Appareils**
- `GPIO`, `I2C`, `SPI`, `UART`, `PWM`, `Servo`, avec les mêmes méthodes et messages d’erreur que l’interpréteur

**Machines à états**
- états, événements avec paramètres, gardes, transitions globales
- `m.state`, `m.send("event")`, `reset()`

**Contrôle**
- `if` / `while` / `for` / `loop`
- `match` sur des nombres, des intervalles, des alternatives (`1 | 2`), des liaisons et des gardes
- `error("...")`
- `every!(period[, count], { ... })` (avec `break`), `repeat!`
- `require` / `ensure`
- `always cond [else { ... }]`, revérifié après chaque appel d’appareil, écriture de champ, écriture globale et transition

**Appels**
- arguments par défaut, arguments nommés, appels entre fonctions et méthodes
- `time::sleep/millis/micros`, fonctions mathématiques intégrées, `implements()`

**Sortie**
- `print`, f-strings, `format(x, ".3f")`
- `q.to("unit")` à l’affichage

**Modules**
- `from "std/drivers/mpu6050" import Mpu6050` et les alias de modules sont aplatis en une seule unité de compilation

**Hors du sous-ensemble statique**
- dictionnaires
- fermetures et lambdas
- `try` / `catch`
- tâches et signaux
- règles `when`
- `match` avec motifs de liste
- construction de chaînes au-delà de l’affichage

Chaque fonction ignorée est listée avec la raison. Un programme dont le premier niveau utilise ces éléments se déploie quand même partout :

- sur une cible microcontrôleur, `tulpa build` place tout le programme sur la [VM Tulpa pour firmware](#the-whole-language-on-a-microcontroller) ;
- sur les cibles hébergées (`sim`, `linux`, ou sans `--target`), `--exe` se replie sur un [paquet](#the-whole-language-in-one-executable).

## Tout le langage sur un microcontrôleur

⟦CODE 1⟧

Quand le programme de premier niveau d’un build firmware ne tient pas dans le compilateur statique, Tulpa le compile en T-code, une forme arborescente compacte du programme, et le fichier objet contient cela au lieu de code machine. `tulpa_dyn.c`, la VM Tulpa pour firmware, l’exécute. La VM est du C11 portable sans dépendance autre que la bibliothèque C ; `tulpa new` et `tulpa runtime` l’écrivent à côté de `tulpa_rt.c`, les modèles de projet la compilent déjà, et l’éditeur de liens l’élimine des firmwares qui n’en ont pas besoin (un clignotant statique pour le Pico reste à 48 Ko).

Tout le langage y tourne : dictionnaires, listes et chaînes (UTF-8), fermetures, `try` / `catch`, `match` avec tous les motifs, structures avec invariants et surcharge des opérateurs, interfaces, machines à états, signaux, règles `when` / `always` / `after … within`, tâches, macros, contrats, unités de mesure (y compris les unités construites à partir de chaînes à l’exécution), modules, appareils, `pack::` et `json::`, ainsi que la bibliothèque standard écrite en Tulpa : `std/plan`, `std/link`, `std/frame`, `std/driver` et ses pilotes, `std/world`, `std/verify`, `std/lipm`, `std/topics`, `std/rtl`, et `std/emu` dans les builds pour la carte simulée.

**Même comportement, vérifié.** La VM est testée face à l’interpréteur : les programmes de `tests/dyn/` et les exemples doivent afficher la même sortie avec les deux, sur l’hôte et sous QEMU, en code Cortex-M0 avec les 256 Ko de RAM du RP2040 et en RV32IMC (le jeu d’instructions de l’ESP32-C3). `tulpa build --target sim --exe --dynamic app.rav -o app` compile n’importe quel programme sur la VM sur votre ordinateur, pour que vous puissiez exécuter exactement ce qu’exécutera la carte.

**Coût.**

| | Cortex-M0, `-Os` |
|---|---|
| Code de la VM (`tulpa_dyn.c`) | 107 Ko de flash |
| Firmware complet avec le formatage des flottants et les maths de la bibliothèque C | environ 200 Ko de flash plus le programme |
| Programme | environ 23 octets de flash par nœud syntaxique (`std/plan` fait 64 Ko, `std/link` 28 Ko) ; il est lu sur place et jamais copié en RAM |
| RAM fixe | 38 Ko (une pile de valeurs de 2048 emplacements ; `-DTULPA_DYN_STACK=N` la modifie) |
| Tas | ce dont ont besoin les objets vivants du programme ; le ramasse-miettes passe lors des appels et des itérations de boucle |

Un Pico (2 Mo de flash, 264 Ko de RAM) exécute un programme qui importe `std/plan` et `std/link` avec de la marge. Il tourne à peu près à la vitesse de la VM bytecode de bureau rapportée au même CPU, ce qui est bien plus lent que du code natif statique : placez une boucle de contrôle qui doit tourner à plusieurs kilohertz dans un programme qui tient dans le sous-ensemble statique.

**Réglages** (définitions de compilation pour `tulpa_dyn.c`) :

| Définition | Par défaut sur microcontrôleur | Signification |
|---|---|---|
| `TULPA_DYN_STACK` | 2048 | emplacements de la pile de valeurs, de 16 octets chacun |
| `TULPA_DYN_C_STACK` | 24576 (44000 dans les modèles Pico et ESP-IDF) | octets de pile C utilisables par la VM ; au-delà, un appel échoue avec une erreur `stack overflow` interceptable au lieu de corrompre la mémoire. Un appel Tulpa imbriqué coûte environ 600 octets : 24 Ko permettent donc une quarantaine de niveaux. Donnez au thread un peu plus que cela (les modèles fixent `PICO_STACK_SIZE` et `CONFIG_ESP_MAIN_TASK_STACK_SIZE` à 48 Ko) |
| `TULPA_DYN_GC_BYTES` | 12288 | allocation minimale entre deux passages du ramasse-miettes |
| `TULPA_DYN_DEPTH` | 2500 | appels Tulpa imbriqués (sur microcontrôleur, la pile C s’épuise d’abord) |

**Ce qui reste sur l’hôte.** Un build s’arrête avec une erreur indiquant la ligne quand un programme utilise :

- `nn::`, `cosim::`, `phone::`, les modules de bus de terrain (`BLE::`, `CAN::`, Modbus) et leurs équivalents `sim::`, `json::load` / `json::save` ;
- des crochets `sim::` dans un build pour du vrai matériel. `sim::gpio_input`, `gpio_level`, `i2c_set`, `i2c_get`, `spi_respond`, `uart_feed`, `advance` et `backend` existent sur la carte simulée.

Ceux-ci échouent à l’exécution avec une erreur interceptable : `input()`, `read_file()` / `write_file()` / `append_file()` et `check()` (le fuzzing de contrats relève de `tulpa test` et `tulpa deploy`, qui s’exécutent avant la compilation du firmware). Les blocs `define_test!` sont ignorés, `dbg!` est muet, et les appels `tlm::` ne font rien.

Autres différences avec l’interpréteur :

- Un programme est soit compilé statiquement, soit exécuté sur la VM, en entier. Mélanger les deux dans une même image firmware n’est pas pris en charge.
- L’horloge compte des microsecondes entières, alors que l’horloge virtuelle de l’interpréteur est un flottant : un horodatage affiché après des centaines d’attentes de 1 ms peut différer d’une milliseconde.
- Une erreur non interceptée affiche `tulpa: runtime error at line N: …` et appelle `tulpa_hal_panic`.
- Une récursion incontrôlée se termine par `stack overflow` ou `value stack overflow` à une profondeur fixée par la mémoire de la carte, et non aux 2500 appels de l’interpréteur.
- `I2C::scan()` renvoie une liste vide sur la carte simulée.

**Tulpa Link.** La VM contient un nœud Tulpa Link complet (découverte, topics typés, livraison fiable et persistante, services, paramètres) : `import "std/link"` fonctionne donc en firmware. Les nœuds en UDP et UART sont chiffrés de bout en bout, comme les nœuds hôtes : l’identité de la carte est intégrée avec `tulpa build --link-identity <key file>`, et `tulpa_hal_random()` du portage HAL fournit les clés éphémères. Voir [Tulpa Link sur un microcontrôleur](link.md#on-a-microcontroller) et [Firmware](link.md#firmware).

## Tout le langage dans un exécutable

⟦CODE 2⟧

Un paquet est le runtime Tulpa avec votre programme et tous les modules qu’il importe (y compris `std/`) réunis dans un seul fichier. Il ne nécessite aucune installation et exécute toutes les fonctionnalités du langage : dictionnaires, fermetures, tâches, `std/plan`, `std/link`, `nn::`. Les arguments placés après le nom de l’exécutable parviennent au programme via `ARGS`.

Quelle voie choisir :

| Cible | Le programme tient dans le sous-ensemble natif | Le programme utilise des fonctionnalités dynamiques |
|---|---|---|
| Bureau, Raspberry Pi, autres Linux | `tulpa build --exe` (code natif statique) | `tulpa bundle`, ou `tulpa build --exe`, qui se replie sur un paquet |
| RP2040, ESP32, Cortex-M, RISC-V | `tulpa build --target <board>` (code natif statique) | la même commande : le programme tourne sur la [VM Tulpa pour firmware](#the-whole-language-on-a-microcontroller) |

`tulpa deploy` enchaîne tout le parcours pour un projet `tulpa new` : prouver, vérifier sur le simulateur, compiler avec le SDK de la carte, flasher. Voir [Simulation et vérification](simulation.md).

**Unités d’affichage.** L’interpréteur mémorise l’unité d’affichage de chaque grandeur : `1[deg]` s’affiche donc `1 deg`. Le code natif stocke des valeurs SI et affiche donc `0.0174533 rad`, sauf si vous écrivez `.to("deg")`. Les valeurs, comparaisons et vérifications de contrats sont identiques dans les deux cas.

## Projets firmware

`tulpa new <dir> --board <board>` écrit trois choses :

- `app.rav` : une machine à états qui fait clignoter une LED, avec une enveloppe `always` et une boucle `every!`. Essayez-la d’abord avec `tulpa --virtual-time app.rav`.
- Les fichiers de build de la carte. Leur étape de build appelle `tulpa build --target <board>`.
- Une copie du runtime.

**RP2040**

⟦CODE 3⟧

**ESP32-C3 et les autres puces ESP**

⟦CODE 4⟧

**Linux (Raspberry Pi et autres cartes)**

⟦CODE 5⟧

La sortie `print` du programme va vers la console de la carte : stdio USB/UART sur le Pico, la console IDF sur l’ESP32, stdout sous Linux. Quand un contrat, un invariant ou un moniteur `always` est violé, le programme appelle `tulpa_hal_panic(msg)`. Cette fonction affiche le message puis arrête ou réinitialise la carte. Définissez votre propre `tulpa_violation(const char *msg)` pour déclencher plutôt un arrêt d’urgence.

## Appeler Tulpa depuis C

Chaque fonction compilée est exportée sous `tulpa_<name>` et chaque méthode sous `tulpa_<Struct>_<method>`. `app.h` les déclare, avec la disposition C de chaque structure (`tulpa_<Struct>`). Les paramètres de grandeurs sont passés dans l’unité déclarée : une fonction qui prend `v: [km/h]` reçoit des km/h depuis C.

Si le programme a du code de premier niveau, celui-ci devient `void tulpa_entry(void)`, appelée par le `main.c` de la carte.

## Couches du runtime

⟦CODE 6⟧

| Portage | Fichier | Reposant sur |
|---|---|---|
| sim | `hal/sim.c` | horloge virtuelle, bancs de registres I2C, file de réponses SPI |
| linux | `hal/linux.c` | `/dev/gpiochipN` (uAPI v2, `TULPA_GPIOCHIP`), `/dev/i2c-N`, `/dev/spidevB.C`, termios, PWM sysfs |
| pico | `hal/pico.c` | `hardware_*` du Pico SDK |
| esp_idf | `hal/esp_idf.c` | `i2c_master`, `spi_master`, LEDC, UART et `esp_timer` d’IDF 5.x |

## Porter sur une nouvelle carte

`tulpa runtime <dir> --target cortex-m4f` écrit `tulpa_hal.h`, `tulpa_rt.c` et `hal_template.c`. Le modèle part d’une copie du portage du simulateur, qui implémente chaque fonction. Remplacez le corps de chaque fonction par le code de votre carte. Il y en a une vingtaine :

⟦CODE 7⟧

Chaque structure d’appareil possède un emplacement `void *hw` pour la poignée propre au portage. Les fonctions renvoient 0 en cas de succès. Quand l’une renvoie une erreur, le runtime lève le même message d’erreur que l’interpréteur. `TULPA_MAX_XFER` fixe le plus grand transfert sur bus (256 octets par défaut).

## Comment c’est vérifié

- **Simulateur.** `cargo test` compile `examples/native`, `examples/drivers` et les programmes de test v3.3 avec `--target sim --exe`, et compare leur sortie octet pour octet avec celle de l’interpréteur.
- **Cortex-M0.** `tests/firmware/run_qemu_m0.sh prog.rav` compile en croisé un programme pour Cortex-M0, l’exécute sur un BBC micro:bit émulé (`qemu-system-arm -M microbit`, semihosting newlib), puis compare la sortie à celle de l’interpréteur.
- **RISC-V.** `tests/firmware/run_qemu_riscv32.sh` fait de même pour le code esp32c3 sur `qemu-system-riscv32 -M virt`.
- **Builds de cartes.** La CI compile l’ossature `rp2040` avec le Pico SDK et vérifie que chaque cible firmware produit un fichier objet.
