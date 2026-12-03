# Bibliothèques Tulpa

Tulpa comporte sept modules natifs (écrits en Rust, toujours disponibles, depuis la 3.2) et une bibliothèque `std/` de modules écrits en Tulpa (3.2 ; le SDK des pilotes en 3.3 ; l’autonomie, le middleware et la simulation en 3.4). Ensemble, ils permettent d’écrire en Tulpa toute la pile d’un robot : contrôleurs qui apprennent, protocoles de communication, modèles matériels et conception de cartes. Le projet Morty de .RAV IDE (`workspace/morty`) les utilise tous.

| Module | Nature | À quoi il sert |
|---|---|---|
| `nn::` | natif | Tenseurs avec différentiation automatique en mode inverse, MLP, Adam/SGD, normaliseurs glissants, politiques gaussiennes, export ONNX |
| `pack::` | natif | Empaquetage binaire façon `struct` de Python, tableaux `f32`, CRC-16/32, COBS |
| `json::` | natif | Encodage et décodage JSON, fichiers |
| `tlm::` | natif | Télémétrie pour les graphiques en direct, événements et liens d’artefacts de .RAV IDE |
| `cosim::` | natif | Piloter un moteur physique (.RAV IDE/MuJoCo) en lock-step via TCP |
| `mujoco::` | natif (`--features mujoco`) | MuJoCo via son API C : MJCF/URDF, environnements parallèles, instantanés, jacobiennes, contacts ([guide](robotics.md)) |
| `proc::` | natif | Processus : exécution, démarrage, pipelines, délais, signaux, limites de ressources, politique des processus ([guide](processes.md)) |
| `std/mujoco` | Tulpa | Simulation de robots typée et consciente des unités, sur le backend natif ou de co-simulation ([guide](robotics.md)) |
| `std/gym` | Tulpa | Environnements RL : MuJoCo (vectorisé), MJX (par lots sur GPU), termes de récompense, randomisation de domaine, curriculums, tâches analytiques ([guide](rl.md)) |
| `std/proc` | Tulpa | Superviseurs avec politiques de redémarrage, pools de travailleurs, travailleurs en lignes JSON, exécution distante via Link ([guide](processes.md#remote-execution-over-tulpa-link)) |
| `std/rtl` | Tulpa | Simulation RTL au cycle près avec chronogrammes VCD |
| `std/eda` | Tulpa | Saisie de schémas en code : ERC, budgets de puissance avec unités, export de netlist et de nomenclature |
| `std/rl` | Tulpa | PPO, SAC, TD3, DQN, replay, boucle d’entraînement, expériences, déploiement, export ONNX, backends JAX/PyTorch ([guide](rl.md)) |
| `std/lipm` | Tulpa | Pendule inversé linéaire, ZMP, point de capture, polygones de sustentation |
| `std/walker` | Tulpa | Marche bipède : planification des pas, commande à prévision de ZMP, trajectoires d’oscillation, CI de jambe à 6 DDL, compensation de gravité, ajustement du pas par point de capture |
| `std/topics` | Tulpa | Publication/abonnement typés façon ROS, construits sur les signaux |
| `std/frame` | Tulpa | Tramage de paquets COBS + CRC-16 pour UART/BLE/sockets |
| `std/plan` | Tulpa | Autonomie : arbres de comportement, planification GOAP, décomposition HTN, choix par utilité, missions (3.4) |
| `std/link` | Tulpa + natif | Middleware Tulpa Link : topics, services et paramètres typés par unités, découverte, QoS (3.4) ; chiffrement de bout en bout, services qui authentifient l’appelant |
| `std/world`, `std/emu` | Tulpa | Physique 2D déterministe ; MPU-6050 / PCA9685 / MCP3008 émulés avec injection de pannes (3.4) |
| `std/verify` | Tulpa | Exploration exhaustive bornée des ordres d’événements ; vérifications de déterminisme (3.4) |
| `std/driver` | Tulpa | SDK des pilotes : interfaces `Driver`/`Imu`/`Thermometer`/`Rangefinder`/`Adc`/`PwmController`, utilitaires de bits, `Regmap` (3.3) |
| `std/drivers/*` | Tulpa | Pilotes IMU MPU-6050, PWM/servo PCA9685 et CAN MCP3008 ; compilation native pour RP2040/ESP32 (3.3) |

`pack::` et `json::encode` / `json::decode` sont aussi intégrés à la [VM Tulpa pour firmware](embedded.md#the-whole-language-on-a-microcontroller) : le code de tramage et de configuration tourne donc sur un microcontrôleur. `nn::`, `cosim::` et `json::load` / `save` nécessitent une cible bureau ou Linux. En firmware, `json::decode` signale un document invalide par la position du caractère.

## Chemin de recherche des bibliothèques

`import "std/rtl"` (ou simplement `import "rtl"` s’il n’existe pas de fichier local de ce nom) se résout, dans l’ordre, dans :

1. le dossier du fichier qui importe (comme avant)
2. chaque entrée de `$TULPA_PATH`
3. `<tulpa binary>/../lib/tulpa`, l’arborescence installée utilisée par le `.deb`, l’archive et le paquet de .RAV IDE
4. `<tulpa binary>/lib`
5. le `stdlib/` de l’arborescence des sources, pour les builds `cargo build`

## `nn::` : tenseurs et différentiation automatique

Les tenseurs sont des matrices `f64` 2D denses, en ordre ligne par ligne. Un vecteur est `1×n` et un scalaire `1×1`. Toute opération sur un tenseur qui requiert des gradients est enregistrée. L’appel de `loss.backward()` remplit ensuite `.grad()` sur chaque paramètre ayant contribué à `loss`.

⟦CODE 0⟧

**Constructeurs :**
- `tensor(data, requires_grad=false)`, `param(data)`
- `zeros(r, c)`, `ones`, `full(r, c, v)`
- `randn(r, c, scale=1)`, `rand`, `eye(n)`
- `cat(list, dim=1)`, `stack(rows)`

**Méthodes des tenseurs :**
- **Forme et accès :** `shape rows cols numel item tolist flat row(i) get(i,j) set(i,j,v)`
- **Arithmétique :** `+ - * /` avec des tenseurs (diffusion de `1×n`, `n×1`, `1×1`) ou des nombres. `matmul`/`mm`, `pow`, `square`, `sqrt`, `abs`, `neg`, `scale`, `add_scalar`
- **Activations :** `tanh relu sigmoid softplus exp log clamp(lo, hi) dropout(p, training)`
- **Réductions :** `sum(dim=nil)`, `mean(dim=nil)`. `dim` vaut 0 (sur les lignes) ou 1 (sur les colonnes). Aussi `max min argmax norm isfinite`
- **Remodelage :** `t()`, `slice_cols(a, b)`, `slice_rows(a, b)`
- **Autograd :** `backward grad zero_grad detach param clone`
- **Réseaux cibles :** `copy_from(t)`, `lerp_from(t, tau)`

**Couches :**
- `Linear(in, out, gain=1)` possède `forward params weight bias`.
- `MLP(sizes, act, dropout, out_act, out_gain)` possède `forward params n_params train(bool) eval save(path) load(path) copy_from(other, tau=1)`.

**Optimiseurs :** `Adam(params, lr=1e-3, weight_decay=0)` et `SGD(params, lr=0.01, momentum=0)`. Tous deux possèdent `step zero_grad grad_norm clip_grad(max) set_lr lr steps`.

**Utilitaires :**
- `Scaler(features, clip=10)` : moyenne et écart type glissants de Welford pour la normalisation en ligne. Méthodes : `update(rows) transform(rows) mean std count ready(n) save load`.
- `mse(a, b)`
- `gaussian_log_prob(x, mu, log_std)`, qui renvoie `R×1`
- `sample_gaussian(mu, log_std)`
- `save(path, params)`, `load(path, params)`
- `gauss(mu, s)`, `uniform()`, `seed(n)`

Performances : les noyaux matriciels tournent en Rust, si bien qu’un réseau 60→256→256→128→60 s’entraîne à des milliers d’échantillons par seconde, même depuis du Tulpa interprété.

## `pack::` : dispositions binaires

⟦CODE 1⟧

**Codes de format :**
- Ordre des octets : `<` (little-endian, par défaut), `>` ou `!` (big-endian)
- Codes : `x b B ? h H i I q Q f d`
- Les compteurs de répétition fonctionnent comme en Python : `"<60f"`

Les valeurs peuvent être passées en arguments séparés ou en une seule liste. Les entiers hors plage sont des erreurs ; ils ne bouclent jamais.

## `json::`

`json::encode(v, pretty=false)`, `json::decode(s)`, `json::load(path)`, `json::save(path, v)`.
- Les grandeurs sont encodées par leur valeur SI.
- Les structures sont encodées en objets.
- Les tenseurs sont encodés en listes imbriquées.

## `tlm::` : télémétrie

Quand `TULPA_TELEMETRY=1` est défini (.RAV IDE le définit), ces appels émettent des lignes `@@tlm {json}` sur stdout. Sinon ils ne font rien : les programmes restent silencieux en ligne de commande.

- `tlm::plot(name, value, t=nil)` ajoute un échantillon à une série de graphique en direct. Sans `t`, la série est tracée en fonction du temps écoulé depuis le démarrage du programme.
- `tlm::event(name, data)` envoie un marqueur ou un événement de journal.
- `tlm::status(text)` met à jour la barre d’état de l’IDE.
- `tlm::artifact(path, kind)` fait proposer par l’IDE l’ouverture d’un fichier produit par le programme (VCD, CSV ou netlist).
- `tlm::enabled()` indique si la télémétrie est active.

## `cosim::` : co-simulation

⟦CODE 2⟧

- **Protocole :** JSON-RPC délimité par des retours à la ligne sur TCP. Les requêtes sont `{"id", "method", "params"}` ; les réponses `{"id", "result"}` ou `{"id", "error"}`.
- **Méthodes :** `info reset observe step(ctrl, substeps) set_ctrl set_state apply_force(body, f, torque) plot log call(method, params) close addr`.
- **Observations :** `time qpos qvel ctrl sensors{name: [..]} com com_vel bodies contacts`.
- **Exécution :** *Run in Simulator* de .RAV IDE et `ravide-cli run prog.rav --model m.xml` démarrent le serveur et définissent `TULPA_COSIM` pour vous.
- **Autres moteurs :** n’importe quel moteur peut être relié en implémentant les mêmes quelques méthodes.

## `std/rtl` : simulation RTL

Sémantique au niveau transfert de registres, comme en Verilog :
- Les fils (`sim.sig`) sont pilotés dans `comb(self)`.
- Les registres (`sim.reg`) sont chargés avec `.d(v)` dans `seq(self)`. Tous les registres sont validés ensemble sur le front d’horloge.
- `sim.trace("out.vcd")` écrit un fichier VCD standard que vous pouvez ouvrir dans le visualiseur de chronogrammes de .RAV IDE ou dans GTKWave.

La bibliothèque fournit les briques `Divider` et `Fifo`. Le dossier `fpga/` de Morty contient un cœur UART + régulateur de couple complet, vérifié au bit près face à un modèle comportemental.

## `std/eda` : les cartes en code

**Construire une carte :** `Board.part(ref, kind, value, pins, cost, draw: [W])`, `regulator(ref, kind, value, input_rail, outputs, efficiency)`, `power(net, volts)`, `ground(net)`, `connect(net, pins)`, `decouple(part, pin, gnd, count)`.

**La vérifier :**
- `erc()` signale les broches non connectées, les broches d’alimentation ou de masse sur le mauvais type de réseau, et les réseaux vides ou à une seule broche.
- `power_budget()` additionne la charge de chaque rail en unités réelles (`[W]`, `[V]`, `[A]`) en remontant à travers le rendement des régulateurs.

**Sortie :** `bom()`, `total_cost()`, `write_netlist`, `write_bom`, `write_json`.

## `std/rl`, `std/lipm`, `std/topics`, `std/frame`

Voir le commentaire d’en-tête de chaque fichier de `stdlib/` pour un exemple exécutable.
- **`rl` :** `PPO(obs_dim, act_dim, hidden, lr, clip, epochs, ...)` avec `act(obs, deterministic)`, `buffer.add`, `update(last_obs)`, `save/load`.
- **`lipm` :** `omega`, `capture_point`, `zmp`, `residual`, `step`, `support_polygon`, `margin`, `hull`.
- **`walker` :** `plan_steps`, `adjust_step`, `dcm`, `Gait`, `zmp_reference`, `Preview` (`step`, `reset`, `set_state`, `zmp`), `swing`, `swing_yaw`, `leg_ik`, `leg_fk`, `leg_jacobian`, `support_torques`, `Walker` (`start`, `update`, `set_landing`, `dcm_ref`). Morty Mk II marche avec (`examples/morty/lib/gait.rav` dans Tulpa Field).
- **`topics` :** `Bus.publish/subscribe/topic`, plus les constructeurs `JointState`, `Wrench`, `Imu` et `Float64MultiArray`.
- **`frame` :** `encode(payload, type, seq)` et `Decoder.feed(bytes)`, qui se resynchronise sur le `0x00` suivant après une corruption.

## `std/driver` et `std/drivers/*`

Interfaces implémentées par les pilotes matériels (`struct X impl Imu`), utilitaires de bits et d’octets sur entiers qui se compilent nativement, et pilotes de référence. Le guide complet se trouve dans le [SDK des pilotes](drivers.md), et la compilation de pilotes pour microcontrôleurs dans [Cibles natives et embarquées](embedded.md).

## `std/plan`, `std/link`, `std/world`, `std/emu`, `std/verify`

- [Autonomie](autonomy.md) : `std/plan`.
- [Tulpa Link](link.md) : `std/link` (le transport natif est `tlink::` ; utilisez-le via `std/link`).
- [Simulation et vérification](simulation.md) : `std/world`, `std/emu`, `std/verify`.

## `depin::` et `std/depin`

Identité des appareils (Ed25519, adresses compatibles Solana), enveloppes signées, registre du vérificateur (admission, reçus, époques, racines de Merkle) et répartitions exactes des récompenses. Voir [DePIN](depin.md).

## `std/fleet` et `std/ros2`

L’agent de flotte côté robot et la console de l’opérateur, ainsi que le pont ROS 2. Voir [Opérations de flotte](fleet.md).
