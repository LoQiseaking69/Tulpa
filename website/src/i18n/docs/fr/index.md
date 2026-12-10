# Introduction

<img src="../assets/img/tulpa-logo-768.webp" alt="Tulpa" width="220" style="border-radius:16px;margin:0 0 8px">

Bienvenue dans la documentation de **Tulpa**, un langage de programmation aux airs de Python et propulsé par Rust pour la robotique, les systèmes embarqués et l’informatique physique, ainsi que des produits construits autour de lui.

L’idée centrale de Tulpa est qu’un logiciel qui interagit avec le monde physique doit pouvoir exprimer les règles de ce monde. Unités de mesure, contrats d’ingénierie, machines à états, règles réactives, contraintes temporelles et enveloppes de sécurité font partie du langage lui-même, et non de bibliothèques externes.

## L’écosystème

| Produit | Ce que c’est | Plateformes | Version |
|---|---|---|---|
| **Tulpa** | Le langage et sa chaîne d’outils : interpréteur, VM bytecode, compilateur LLVM, VM pour firmware, LSP | Linux, macOS, Raspberry Pi, RP2040, ESP32 | 3.6.0 |
| **.RAV IDE** | IDE de bureau et suite de simulation : co-simulation MuJoCo, télémétrie, preuves, déploiement | Installateur Windows ; Linux et macOS depuis les sources | 2.5.0 |
| **Tulpa Field** | Tout le runtime sur votre téléphone : éditeur, capteurs, co-simulation 3D, REPL | Android 8.0+, iOS 16+ | 1.6.0 |
| **TulpaTutor** | Cours interactif sur le vrai runtime compilé en WebAssembly | Web, Android, iOS | 1.1.0 |
| **Tulpa AI** | Assistant agentique qui écrit, corrige et explique du Tulpa et le vérifie avec le compilateur | Web, Android, iOS (aperçu public) | 0.2.0 |

[Comment tout s’articule](ecosystem.md) explique quel produit choisir et comment ils partagent la même chaîne d’outils.

## Organisation de cette documentation

| Section | Contenu |
|---|---|
| **Premiers pas** | Installer la chaîne d’outils et l’IDE, écrire et exécuter votre premier programme, et comment les produits s’articulent. |
| **Langage Tulpa** | Le guide complet du langage, les bibliothèques, l’intégration des appareils, le SDK des pilotes, les cibles natives et embarquées (RP2040, ESP32), l’autonomie, le middleware Tulpa Link, la simulation et les preuves, la CLI et la configuration de l’éditeur, plus une galerie d’exemples exécutables. |
| **.RAV IDE** | Une visite de l’IDE, les fichiers de projet et configurations d’exécution, le protocole de co-simulation, la télémétrie, le terminal intégré, l’usage sans interface en CI et le projet inclus de l’humanoïde Morty. |
| **Tulpa Field** | Installation sur Android et iOS, le module `phone::`, la co-simulation 3D et la compilation des apps. |
| **TulpaTutor** et **Tulpa AI** | Ce que couvre chacun et comment il fonctionne. |
| **Projet** | Feuille de route, licences et comment contribuer à cette documentation. |

> [!TIP]
> Nouveau venu ? Lisez le [démarrage rapide](quickstart.md), puis parcourez les sections du [guide du langage](language-guide.md) sur les **unités**, les **machines à états** et les **enveloppes de sécurité**. C’est ce qui distingue Tulpa. Si vous préférez apprendre de façon interactive, [TulpaTutor](tutor.md) tourne dans votre navigateur.

## Dépôts sources

- [Tulpa](https://github.com/LoQiseaking69/Tulpa) : le langage, la chaîne d’outils, la bibliothèque standard et l’extension VS Code.
- [dotRAV_IDE](https://github.com/LoQiseaking69/dotRAV_IDE) : l’IDE, le co-simulateur, l’installateur Windows et le projet Morty.
- [TulpaTutor](https://github.com/LoQiseaking69/TulpaTutor) : le cours interactif pour le web, Android et iOS.
- Tulpa Field se trouve dans ce dépôt, sous `android/` et `ios/`.
