# Simulation de robots avec MuJoCo

Tulpa pilote [MuJoCo](https://mujoco.org) de deux façons, derrière une seule API :

| Backend | Où tourne MuJoCo | Ce que vous obtenez | Comment l’obtenir |
|---|---|---|---|
| `native` | Dans le processus Tulpa, via l’API C de MuJoCo (`mujoco::`) | Tout ce qui suit, y compris les environnements parallèles | Compilez Tulpa avec `--features mujoco` |
| `cosim` | Dans un co-simulateur via TCP (`cosim::`) : .RAV IDE, le serveur embarqué de Tulpa Field, une machine distante ou un pont vers un autre moteur | Avance, observation, réinitialisation, état, forces ; avec un serveur protocole 2 (.RAV IDE 2.4+, Tulpa Field), aussi champs, instantanés, jacobiennes, matrice de masse, contacts, scène et options physiques | Lancez sous .RAV IDE (*Run in Simulator*), ou définissez `TULPA_COSIM=host:port` |

Les programmes utilisent `std/mujoco`, qui choisit le backend :

⟦CODE 0⟧

Le même programme donne les mêmes nombres sur les deux backends. Les suites de tests le vérifient : un maintien PD sur le pendule fourni se stabilise à 40,4° sur les deux.

## Compiler avec MuJoCo natif

⟦CODE 1⟧

Le build compile `native/mujoco/tulpa_mj.c` avec les en-têtes du MuJoCo qu’il trouve, puis lie cette bibliothèque. Comme cette couche d’adaptation est compilée avec les en-têtes installés, aucune disposition de structure MuJoCo n’est codée en dur dans Tulpa : toute version 3.x ou 4.x convient. Ordre de recherche :

1. `$MUJOCO_DIR` (une archive de version ou un préfixe d’installation avec `include/` et `lib/`)
2. `android/mujoco/<abi>` (les builds de Tulpa Field issus de `android/ci/build-mujoco.sh` ; `host` pour les cibles bureau), pour que le cœur et les tests hôte de Field lient le même MuJoCo
3. le dossier du paquet Python `mujoco` (`include/` + `libmujoco.so.*`)

Sans cette fonctionnalité, `mujoco::available()` vaut `false` et `mujoco::load` explique comment l’activer.

## Référence de `std/mujoco`

**Ouverture :** `mj.open(model, backend: "auto", envs: 1, addr: nil)` renvoie un `Sim`. `"auto"` utilise le natif quand ce Tulpa l’a, sinon cosim quand `TULPA_COSIM` est défini. Un chemin de modèle relatif est cherché d’abord depuis le répertoire de travail, puis depuis le dossier du programme exécuté : `mj.open("arm.xml")` trouve donc un modèle rangé à côté du programme, quelle que soit la façon de le lancer.

**`Sim`**

| Méthode | Renvoie / fait |
|---|---|
| `joint(name)`, `actuator(name)`, `sensor(name)`, `body(name)` | Poignées typées (l’erreur liste les noms valides) |
| `joint_names() actuator_names() sensor_names() body_names() info()` | Structure du modèle |
| `reset(key: nil, env: 0)`, `reset_all(key)` | Réinitialise sur une image clé (nom ou indice) ; `-1` = valeurs par défaut du modèle |
| `step(n: 1, env: 0)` | Applique les commandes préparées, avance de `n` pas, renvoie le temps `[s]` |
| `step_all(n)` | Fait avancer chaque environnement (avec des threads en natif) |
| `run(duration, controller, every: 1)` | Appelle `controller(sim, t)` tous les `every` pas |
| `time() timestep() observe() qpos() qvel() set_state(qpos, qvel)` | État |
| `snapshot()`, `restore(snap)` | État d’intégration complet, exact au bit près |
| `physics()`, `configure(timestep:, gravity:, wind:, density:, viscosity:, iterations:, tolerance:, integrator:)` | Options physiques, avec unités |
| `jacobian(body: / site:)`, `mass_matrix()`, `inverse_dynamics()`, `contacts()`, `scene()` | Requêtes de dynamique |
| `field(name)`, `set_field(name, values)` | Tableaux MuJoCo bruts (`qpos`, `xfrc_applied`, `body_mass`, `geom_friction`, ...) |
| `set_mass(body, mass)`, `save(path)` | Modifications du modèle (natif) ; les constantes dérivées sont recalculées |
| `supports(cap)`, `capabilities()` | Ce que ce backend sait faire |

**Poignées**

- `Joint` : `pos()` en `[rad]` ou `[m]`, `vel()` en `[rad/s]` ou `[m/s]`, `range()`, `set(value)` (plage vérifiée si limitée), `qpos()` pour les liaisons rotule ou libres.
- `Actuator` : `command(u)` prépare une commande, écrêtée à `ctrlrange` si limitée et comptée dans `saturations`. Aussi `commanded()`, `force()`, `range()`.
- `Sensor` : `read()` renvoie un flottant pour les capteurs 1D, une liste sinon.
- `Body` : `pos()` en `[m]`, `push(force, torque)` (un effort externe persistant ; `push()` l’efface), `jacobian()`.
- `Recorder` : `record({name: value, ...})` et `csv(path)`. Il alimente les graphiques de .RAV IDE quand la télémétrie est active.

## `mujoco::` (module natif)

`mujoco::load(path, envs)` renvoie un `MjSim` qui répond aux méthodes du co-simulateur (`info reset observe step set_ctrl set_state apply_force close`) : le code `cosim::` y tourne donc sans modification. Il ajoute :

- `advance(n, env)` : avance sans construire d’observation.
- `step_all(ctrls, n, threads)` : fait avancer chaque environnement sur des threads parallèles. Les résultats égalent exactement une avance en série.
- `get / set / get_all(field)` : tableaux bruts.
- `state / restore / copy_env`, `option / set_option`, `jacobian(kind, name)`, `mass_matrix`, `inverse`.
- `contacts`, `scene`, `id / name`, `joints / actuators / sensors`, `warnings`, `set_const`, `save_xml`.

Chaque modèle a `envs` `mjData` indépendants partageant un même `mjModel`. Faire avancer des environnements distincts depuis des threads différents est sûr, car MuJoCo ne fait que lire le modèle pendant l’avance. C’est la voie CPU pour les rollouts parallèles. Pour une simulation par lots sur GPU, `gym.MjxEnv` exécute le modèle sur MJX (voir [`gym.MjxEnv` dans rl.md](rl.md)).

## Protocole de co-simulation 2

Le serveur de .RAV IDE (`tulpa_bridge/cosim_server.py`) et le co-simulateur embarqué de Tulpa Field ajoutent ces méthodes au protocole d’origine : `capabilities get set state restore option set_option jacobian mass_matrix inverse contacts scene time warnings`. `info` indique `"protocol": 2`. `std/mujoco` demande `capabilities` au serveur et se replie sur le sous-ensemble du protocole 1 s’il ne reçoit pas de réponse.

Tulpa Field répond au protocole 2 avec le propre code `mujoco::` du cœur, exécuté sur le modèle qu’il a chargé : les résultats correspondent exactement au backend natif ; la suite de tests de Field exécute des programmes `std/mujoco` face à lui et le vérifie. N’importe quel moteur peut se joindre en implémentant les méthodes du protocole 1 : c’est ainsi que se branchent les ponts Genesis ou Gazebo.

## Prise en charge dans l’éditeur (LSP)

`tulpa lsp` lit les modèles qu’un programme charge : les chaînes littérales se terminant par `.xml`, `.mjcf` ou `.urdf`, résolues par rapport au dossier du fichier, à la racine du projet et au répertoire de travail. Il s’en sert pour :

- **Les diagnostics.**
  - Les noms dans `.joint("…")`, `.actuator("…")`, `.sensor("…")`, `.body("…")` et `jacobian(site: …)` que le modèle ne définit pas sont signalés, avec une suggestion « vouliez-vous dire ».
  - Les fichiers de modèle introuvables aussi.
  - Ainsi que les problèmes du modèle : plages articulaires ou de commande vides, `ctrllimited` sans `ctrlrange`, et actionneurs pilotant des liaisons inexistantes.
- **La complétion.** Dans `.joint("`, `.actuator("`, `.sensor("`, `.body("` et `site: "`, il propose les noms du modèle, chacun avec son type, sa plage et sa cible.
- **Le survol.** Un nom affiche son type de liaison, son unité et sa plage, ou la cible, le rapport et la plage de commande de son actionneur, plus la ligne du fichier de modèle d’où il vient. Un chemin de modèle affiche un résumé du modèle. Les méthodes des poignées affichent leurs unités physiques : `pos()` est en `[rad]` ou `[m]`, `time()` en `[s]`, etc.
- **L’accès à la définition.** Saute d’un nom à son élément dans le fichier MJCF ou URDF.

Tulpa Field propose le même espace de travail sur le téléphone (onglet Sim ▸ Robotics) : l’arbre du modèle avec la validation de ce serveur de langage, des curseurs d’actionneurs et de liaisons, les options physiques, les instantanés, l’enregistrement de trajectoires avec export CSV et le navigateur d’expériences.

.RAV IDE ajoute un panneau et un menu **Robotics** :
- **Model :** un arbre des liaisons, actionneurs, capteurs, corps et sites, plus **Validate**.
- **Control :** des curseurs pour les liaisons et les actionneurs.
- **Physics :** pas de temps, gravité, intégrateur et itérations du solveur.
- **Record :** enregistrement de trajectoires avec relecture et export CSV, et instantanés exacts.
- **Experiments :** un navigateur des exécutions `rl.Experiment`, avec des graphiques de métriques.

## Notes par plateforme

| Plateforme | native | cosim |
|---|---|---|
| Linux, macOS, Windows | oui (`--features mujoco`) | oui |
| Android (Tulpa Field) | oui : `core-mujoco`, activé par défaut dans `android/native` ; testé sur l’hôte et dans le test rapide sur émulateur de la CI | oui : le co-simulateur embarqué, protocole 2 |
| iOS | fonctionnalité facultative `core-mujoco` de `ios/native`, pas encore compilée pour les appareils | oui : le co-simulateur embarqué, ou un distant |
| Microcontrôleurs | non (`mujoco::` est réservé à l’hôte, comme `nn::` et `cosim::`) | non |

Le rendu des pixels reste aux IDE : .RAV IDE utilise le moteur de rendu de MuJoCo, et Tulpa Field sa propre vue GL. `scene()` exporte les types de géométrie, tailles, poses et couleurs : n’importe quel visualiseur peut donc dessiner l’état courant.
