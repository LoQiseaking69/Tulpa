# Comment tout s’articule

Chaque produit de l’écosystème Tulpa exécute le même langage. Il existe une seule implémentation de Tulpa, dans le dépôt Tulpa, et chaque produit l’embarque au lieu de la réimplémenter :

| Produit | Comment il exécute Tulpa |
|---|---|
| **Tulpa** (la CLI) | Binaire natif compilé depuis le dépôt Tulpa, avec l’interpréteur, la VM bytecode et le backend LLVM |
| **.RAV IDE** | Embarque le binaire `tulpa` et dialogue avec lui via `tulpa lsp`, le REPL et le pont de co-simulation |
| **Tulpa Field** | Lie le runtime Tulpa dans les apps Android et iOS, qui fonctionnent donc hors ligne |
| **TulpaTutor** | Compile le runtime Tulpa en WebAssembly, si bien que le cours tourne dans le navigateur et dans les apps sans serveur |
| **Tulpa AI** | Exécute `tulpa check`, `run`, `test` et `prove` dans un bac à sable pour vérifier ce qu’écrit le modèle |

Un programme qui fonctionne à un endroit fonctionne donc ailleurs, et les exemples de cette documentation, des leçons de TulpaTutor et du guide de Tulpa Field sont tous vérifiés en CI avec la vraie chaîne d’outils.

## Lequel choisir ?

| Vous voulez | Utilisez |
|---|---|
| Apprendre le langage depuis zéro | [TulpaTutor](tutor.md) : leçons, exercices et bac à sable, rien à installer |
| Écrire et tester du logiciel robotique sur un ordinateur | [.RAV IDE](hermisim.md), ou la [CLI](cli.md) avec l’[extension d’éditeur](editors.md) |
| Simuler un robot avec de la physique | La [co-simulation .RAV IDE](cosimulation.md) sur ordinateur, ou [Tulpa Field](android-sim.md) sur téléphone |
| Programmer les capteurs de votre téléphone | [Tulpa Field et le module `phone::`](android-phone.md) |
| Produire un firmware pour un Pico ou un ESP32 | Les [cibles embarquées](embedded.md) de la CLI, ou **Build Firmware for Board…** dans .RAV IDE |
| Obtenir de l’aide pour écrire ou corriger du Tulpa | [Tulpa AI](ai.md) |
| Lancer des vérifications en CI | La CLI, plus le [lanceur sans interface de .RAV IDE](headless.md) pour la co-simulation |

## Le flux de travail

1. **Apprenez** dans TulpaTutor, sur le web ou sur votre téléphone.
2. **Construisez** dans .RAV IDE sur ordinateur ou dans Tulpa Field en déplacement, avec Tulpa AI pour écrire ou corriger le code.
3. **Simulez et vérifiez** : contrats et `tulpa verify`, `tulpa prove`, physique déterministe, puces émulées et co-simulation MuJoCo.
4. **Livrez** avec `tulpa build` et `tulpa deploy` : exécutables natifs, paquets autonomes et firmware pour RP2040, ESP32, Cortex-M et RISC-V.

## Versions

Les versions avancent ensemble. Quand Tulpa publie une nouvelle version, .RAV IDE, Tulpa Field et TulpaTutor passent à ce runtime, et cette documentation est mise à jour avec eux. La [feuille de route](roadmap.md) liste les apports de chaque version, et la [page des téléchargements](../download.html) propose toujours les derniers builds.

## Licences

Tulpa, .RAV IDE, Tulpa Field et TulpaTutor sont à source disponible sous Business Source License 1.1. Tulpa AI est en aperçu public : chat web gratuit, abonnement Pro pour l’agent et les outils. Voir [Licences](licensing.md).
