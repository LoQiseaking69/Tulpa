# Feuille de route

## Publié

### Tulpa

| Version | Points forts |
|---|---|
| **Tulpa 3.7** | Le registre de paquets pour les développeurs externes : identifiants et pages d’auteur, contrôles de publication avec aperçu et confirmation, `tulpa pkg outdated`, `pin` et `resolve`, un cache hors ligne, la prise en charge des proxys et le registre hébergé par défaut. Inclut ce dont SephOS a besoin : la cible `x86_64-kernel`, `os::`, `crypto::` et les E/S de processus. |
| **Tulpa 3.6** | L’écosystème robotique : MuJoCo natif et l’API typée `std/mujoco` (native ou co-simulée, protocole 2) ; un LSP conscient de la robotique ; `proc::` / `std/proc` avec exécution distante via Link ; chiffrement de bout en bout de Tulpa Link sur les nœuds hôtes et firmware, et TLS 1.3 pour la co-simulation ; paquets et registre communautaire avec versions signées et builds natifs par plateforme ; apprentissage par renforcement (PPO, SAC, TD3, DQN) sur MuJoCo, MJX et MuJoCo Warp, avec backends JAX/PyTorch, expériences et export ONNX. |
| **Tulpa 3.5** | Tout le langage sur microcontrôleur : la VM Tulpa pour firmware, utilisée automatiquement par `tulpa build --target <board>` pour les programmes hors du sous-ensemble statique ; un nœud Tulpa Link en firmware sur UDP et UART, avec `tulpa link bridge` ; `pack::` et `json::` en firmware. Sous Business Source License 1.1. |
| **Tulpa 3.4** | Autonomie (`std/plan` : arbres de comportement, GOAP, HTN, missions) ; middleware Tulpa Link (`std/link`) ; preuves statiques (`tulpa prove`) ; physique déterministe et puces émulées (`std/world`, `std/emu`) ; exploration exhaustive (`std/verify`) ; `match` natif ; paquets autonomes et `tulpa deploy`. |
| **Tulpa 3.3** | Interfaces et SDK des pilotes (`std/driver`, pilotes MPU-6050 / PCA9685 / MCP3008) ; compilation native des structures, appareils, machines à états, moniteurs `always` et boucles `every!` ; exécutables autonomes ; cibles embarquées RP2040, ESP32, ESP32-S2/S3/C3/C6 et Cortex-M / RISC-V génériques, avec projets firmware `tulpa new`. |
| **Tulpa 3.2** | Les modules `nn`, `pack`, `json`, `tlm` et `cosim` ; la bibliothèque `std/` (rtl, eda, rl, lipm, topics, frame) ; surcharge des opérateurs pour les objets natifs ; le chemin de recherche des bibliothèques. |
| **Tulpa 3.1** | Code natif typé par unités, CAN et Bluetooth LE, relecture horodatée, extension VS Code et empaquetage des versions. |
| **Tulpa 3.0** | VM bytecode, génération de code LLVM, backend gpiochip, règles temporelles (`when … for`, `after … within … ensure`), horloge virtuelle et LSP. |
| **Tulpa 2.0** | Unités de mesure, types vérifiés à l’exécution, arguments nommés, `\|>`, structures à invariants, machines à états, signaux et règles `when`, moniteurs `always`, modules, fuzzing de contrats (`tulpa verify`), enregistrement et relecture, PWM et Servo. |

### .RAV IDE

| Version | Points forts |
|---|---|
| **.RAV IDE 2.7** | Tulpa 3.7 : la vue Packages (parcourir, installer, mettre à jour, épingler et publier des paquets du registre) et un réglage de registre. La 2.7.1 s’adapte à l’écran au lancement : maximisée sur les portables et les fenêtres de VM, l’éditeur restant la zone principale. Préinstallé sur SephOS. |
| **.RAV IDE 2.6** | Une barre d’activité et une barre latérale à la VS Code, et la colonne de chat Tulpa AI, avec la clé d’API dans le magasin d’identifiants du système. |
| **.RAV IDE 2.5** | Tulpa 3.6 : le panneau et le menu Robotics (validation de modèle, commandes, physique, enregistrement et relecture, expériences RL), le protocole de co-simulation 2 et un serveur de co-simulation sans interface sur TLS 1.3 pour les programmes distants. |
| **.RAV IDE 2.4** | Changement de nom de HermiSim en .RAV IDE, avec une nouvelle identité et de nouvelles captures. Les installations existantes, les projets `hermisim.json` et le dossier `Documents\HermiSim` continuent de fonctionner, et l’installateur met à niveau sur place. Le dépôt est désormais [dotRAV_IDE](https://github.com/LoQiseaking69/dotRAV_IDE). |
| **.RAV IDE 2.3** | Tulpa 3.5 : les builds firmware indiquent le niveau utilisé (code natif statique ou VM Tulpa), une action Link Bridge pour les cartes sur port série, et le projet Firmware VM lab. |
| **.RAV IDE 2.2** | Panneau Proofs, Deploy Project to Board, Bundle, un panneau Network Tulpa Link et le projet inclus Autonomy lab. |
| **.RAV IDE 2.1** | Flux Tulpa 3.3 : Run Natively, Build Firmware for Board…, New Firmware Project…, types d’exécution `native`/`firmware`, coloration et documentation du SDK des pilotes. |
| **.RAV IDE 2.0** | L’IDE Tulpa : éditeur LSP, co-simulation MuJoCo en lock-step, télémétrie, visualiseurs de chronogrammes / machines / nomenclatures, terminal Tulpa, CLI sans interface, installateur Windows et projet Morty. |

### Tulpa Field

| Version | Points forts |
|---|---|
| **Tulpa Field 1.6** | Le runtime Tulpa 3.6 avec MuJoCo natif : un espace de travail robotique (validation de modèle, commandes, physique, instantanés, enregistrement, expériences RL), le protocole de co-simulation 2 sur l’appareil, et une identité Tulpa Link adossée au Keystore pour Link chiffré. |
| **Tulpa Field 1.5** | Tulpa Field sur iPhone et iPad (une app SwiftUI, publiée en IPA et en source AltStore) aux côtés d’Android, sur le runtime Tulpa 3.5, avec un guide et un exemple pour exécuter tout le langage sur un microcontrôleur. |
| **Tulpa Field 1.3** | Le runtime Tulpa 3.4 sur Android : planification, Tulpa Link, physique et émulation de puces, avec de nouveaux exemples et guides. |
| **Tulpa Field 1.2** | Le runtime Tulpa 3.3 sur Android avec le SDK des pilotes, et *Your phone as an Imu* : l’interface `Imu` de `std/driver` implémentée sur les capteurs du téléphone. |

### TulpaTutor

| Version | Points forts |
|---|---|
| **TulpaTutor 1.1** | Un démarrage animé avec le logo du Tutor ailes déployées, et des écrans de lancement natifs noirs qui lui passent la main. |
| **TulpaTutor 1.0** | Le cours interactif sur Tulpa 3.5 compilé en WebAssembly : 60 leçons en 10 modules, 306 extraits exécutables, 60 exercices corrigés, 122 questions de quiz, 14 défis et la Certification de maîtrise. Web, Android et iOS. |

### Tulpa AI

| Version | Points forts |
|---|---|
| **Tulpa AI 0.2 (aperçu)** | L’assistant agentique des développeurs Tulpa sur Android et iOS : chat en streaming, un agent qui vérifie et répare son code avec la vraie chaîne d’outils, et un modèle spécialisé sur des données Tulpa vérifiées par le compilateur, mis en service seulement quand il bat son prédécesseur à l’examen. |

## Prévu

- CAN-FD et ISO-TP (diagnostic UDS) au-dessus de la couche CAN.
- Mode périphérique BLE (serveur GATT), pour qu’un Raspberry Pi puisse servir de capteur.
- Code statique et code VM dans une même image firmware (une boucle de contrôle native qui appelle un programme VM).
- Davantage de pilotes de référence (BMP280, VL53L0X, INA219) et un paquet de support de cartes STM32.
- Publication de l’extension VS Code sur le Marketplace et sur Open VSX.

## Périmètre actuel

Être clair sur les limites fait partie de la conception :

- La compilation native statique couvre les structures, appareils, machines à états, moniteurs, `match` et boucles temporelles. Dictionnaires, fermetures, `try`, tâches et signaux tournent sur l’interpréteur, dans les paquets et, sur microcontrôleur, sur la VM Tulpa pour firmware, à la vitesse de l’interpréteur. Une image firmware est soit du code natif statique, soit un programme VM, pas un mélange.
- `nn::`, `cosim::`, les modules de bus de terrain, l’accès aux fichiers et le fuzzing de contrats ne tournent que sur les cibles bureau et Linux.
- `tulpa prove` travaille fonction par fonction en arithmétique linéaire et traite les flottants comme des réels.
- Le fuzzing de contrats explore des cas de test. Ce n’est pas une preuve mathématique de correction.
- Les enveloppes de sécurité à l’exécution détectent les violations à des points de contrôle définis. Ce ne sont pas des verrouillages de sécurité matériels indépendants.
- L’enregistrement et la relecture valident des interactions et des temps logiciels enregistrés. Ils n’établissent pas l’équivalence entre une simulation et le monde physique.

Les applications qui exigent une certification de sécurité fonctionnelle ont toujours besoin d’une architecture de sécurité indépendante adaptée, de protections matérielles et d’un processus de certification.
