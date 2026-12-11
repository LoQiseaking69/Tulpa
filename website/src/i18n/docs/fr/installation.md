# Installation

Tulpa est livré sous forme d’un binaire unique, `tulpa`, accompagné de la bibliothèque `std/`. .RAV IDE embarque cette chaîne d’outils : sous Windows, l’installateur de l’IDE est donc le moyen le plus rapide d’obtenir les deux.

## .RAV IDE sous Windows (recommandé)

Téléchargez `RAVIDE-Setup-<version>-x64.exe` depuis les [versions de .RAV IDE](https://github.com/LoQiseaking69/dotRAV_IDE/releases). L’installateur :

- embarque l’IDE, MuJoCo et la chaîne d’outils Tulpa (`tulpa.exe` + `std/`)
- peut ajouter `tulpa` à votre `PATH` et associer les fichiers `.rav` / `.tlp`
- s’installe par utilisateur sans droits d’administrateur, ou pour tous les utilisateurs

Les projets modifiables, dont Morty, sont copiés dans `Documents\RAV IDE`.

## Paquets de Tulpa

Les paquets sont produits par le workflow `release` à chaque tag `v*` et joints aux [versions de Tulpa](https://github.com/LoQiseaking69/Tulpa/releases).

| Plateforme | Paquet | Installation |
|---|---|---|
| Linux x86_64 / arm64 / armv7 (Raspberry Pi 3/4/5) | `tulpa-<version>-<target>.tar.gz` | décompressez, puis `./install.sh` ou `sudo ./install.sh /usr/local` |
| Debian / Ubuntu / Raspberry Pi OS | `tulpa_<version>_<arch>.deb` | `sudo apt install ./tulpa_<version>_<arch>.deb` |
| macOS (Intel / Apple silicon) | `tulpa-<version>-<x86_64\|aarch64>-apple-darwin.tar.gz` | décompressez et placez `tulpa` dans votre `PATH` |
| Windows | Installateur .RAV IDE | voir ci-dessus, ou compilez depuis les sources |
| VS Code | `tulpa-lang-<version>.vsix` | `code --install-extension tulpa-lang-<version>.vsix` |

> [!NOTE]
> La dernière version est la **v3.7.0** : le registre pour les développeurs externes (identifiants et
> pages d’auteur, contrôles de publication avec aperçu et confirmation, `tulpa pkg outdated`, `pin` et
> `resolve`, un cache hors ligne, la prise en charge des proxys et le registre hébergé par défaut), avec la vue
> Packages de .RAV IDE 2.7, en plus de l’écosystème robotique de la 3.6.

## Compiler Tulpa depuis les sources

Nécessite Rust **1.82** ou plus récent.

⟦CODE 0⟧

Installez-le avec `scripts/deploy.sh [PREFIX]`. `scripts/release.sh` produit l’archive, le `.deb` et le `.vsix` pour l’hôte, et `scripts/cross_compile.sh` compile en croisé pour un Raspberry Pi.

La compilation native (`tulpa build`) nécessite en plus **clang 14+** dans votre `PATH`.

Les builds de firmware nécessitent aussi le SDK de la carte :

- **RP2040 :** le [Pico SDK](https://github.com/raspberrypi/pico-sdk) 2.x, avec `PICO_SDK_PATH` défini.
- **Famille ESP32 :** [ESP-IDF](https://docs.espressif.com/projects/esp-idf/) 5.x. Les puces Xtensa (ESP32, S2, S3) nécessitent aussi le clang d’Espressif : `python $IDF_PATH/tools/idf_tools.py install esp-clang`.

## Lancer .RAV IDE depuis les sources (Linux, macOS, Windows)

Clonez les deux dépôts côte à côte, avec Tulpa dans un dossier nommé `tulpa`. .RAV IDE cherche automatiquement `../tulpa/target/release/tulpa`.

⟦CODE 1⟧

### Indiquer une chaîne d’outils à .RAV IDE

.RAV IDE cherche, dans l’ordre : le chemin configuré dans **Settings ▸ Tulpa Toolchain**, la variable d’environnement `TULPA_BIN`, puis `tulpa` dans votre `PATH` et les builds inclus ou voisins. Lancez `python -m tulpa_bridge doctor` pour voir lequel il a choisi.

## Vérifier l’installation

⟦CODE 2⟧
