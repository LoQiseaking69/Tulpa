# Simulation et vérification

Tulpa teste un programme robotique par couches, avec le même fichier source jusqu’à la carte :

| Couche | Outil | Ce que vous obtenez |
|---|---|---|
| Temps déterministe | `--virtual-time`, `sim::virtual_time(true)` | Une horloge simulée qui démarre à 0. Les exécutions se répètent à l’identique. |
| Bus simulés | crochets `sim::`, enregistrement et relecture | GPIO, I2C, SPI, UART, PWM, CAN et BLE sans matériel. |
| Puces émulées | `std/emu` | Des modèles au niveau des registres avec lesquels dialoguent vos vrais pilotes, avec injection de pannes. |
| Physique | `std/world`, `cosim::` | Un monde 2D intégré pour les robots mobiles, ou MuJoCo via .RAV IDE. |
| Réseau simulé | `std/link` | Latence, pertes et partitions pour les systèmes à plusieurs nœuds. |
| Exploration | `std/verify` | Chaque ordre d’événements jusqu’à une profondeur, selon la vraie sémantique. |
| Preuve | `tulpa prove` | Contrats et invariants pour toute entrée. Voir [Prouver la sûreté](safety.md). |
| Équivalence native | `tulpa build --target sim --exe` | Le programme compilé sur le même bus simulé. |
| Déploiement | `tulpa deploy` | Prouver, vérifier, compiler, flasher. |

## Simulation pilote dans la boucle

Le contrôleur utilise ses vrais pilotes. Les pilotes dialoguent avec des puces émulées sur le bus simulé. Les puces sont alimentées par la physique, et les registres des actionneurs pilotent la physique en retour.

⟦CODE 0⟧

`examples/sim_rover` est le programme complet : un rover qui évite un pilier, puis s’arrête quand une panne injectée retire son IMU du bus.

### `std/world`

- `World(dt: 10[ms], seed: 1)`, `wall(x1, y1, x2, y2)`, `arena(width, height)`, `disc(x, y, r)`, `step(n)`. Chaque pas avance aussi l’horloge virtuelle (désactivez-le avec `advance_clock: false`).
- `world.rover(x, y, heading, max_speed, wheel_base, radius)` renvoie un `Rover` à entraînement différentiel :
  - `drive(left, right)` avec des commandes dans -1..1, et `stop()`.
  - Capteurs : `range(angle, limit, sigma)`, `imu(sigma)`, `speed()`, `yaw_rate()`, `yaw()`, `position()`, `odo_l`, `odo_r`, `battery`.
  - Les collisions arrêtent le rover et sont comptées dans `bumps`.
- Les moteurs ont un retard du premier ordre (`tau`), la batterie se vide à l’usage, et le bruit des capteurs vient du générateur à graine du monde. La même graine donne la même exécution sur toutes les machines.

Pour une dynamique complète de corps rigides en 3D, utilisez MuJoCo via `cosim::` dans .RAV IDE.

### `std/emu`

| Modèle | L’alimenter | Le relire |
|---|---|---|
| `emu.Mpu6050(addr)` | `set(ax:, ay:, az:, gx:, gy:, gz:, temp:)` en unités physiques ; il respecte les plages configurées par le pilote | — |
| `emu.Pca9685(addr)` | — | `duty(ch)`, `pulse(ch)`, `frequency()` d’après les registres écrits par le pilote |
| `emu.Mcp3008()` | `feed(volts)` met en file la réponse à la prochaine conversion | — |

L’injection de pannes est la même sur chaque modèle : `chip.fault("offline")` le retire du bus, `"stuck"` fige ses sorties, `"noise"` ajoute un bruit à graine, et `chip.heal()` efface les pannes.

## Explorer chaque ordre d’événements

⟦CODE 1⟧

`explore(make, events, depth, property, key)` construit un système neuf pour chaque exécution et rejoue les séquences d’événements en largeur. Gardes, actions, enveloppes `always`, invariants de structures et contrats s’exécutent tous, et tout échec est signalé avec la plus courte séquence qui le provoque. Un événement est un nom envoyé avec `.send()`, ou une paire `[name, |sys| ...]` pour tout le reste. `complete: true` signifie que tous les états atteignables ont été visités dans la limite de profondeur.

`verify.deterministic(|seed| ..., seeds)` exécute un scénario deux fois par graine et signale la première graine dont les deux exécutions diffèrent.

## De la simulation au matériel

Dans un projet créé par `tulpa new <dir> --board <board>` :

⟦CODE 2⟧

| Étape | Ce qui se passe | Arrête le déploiement quand |
|---|---|---|
| 1. prove | `tulpa prove` sur `app.rav`, puis test de ce qu’il a laissé ouvert | une obligation est réfutée (forçable avec `--force`) |
| 2. check | `tulpa build --target sim --exe` : le programme se compile nativement | il ne compile pas |
| 3. build | Pico SDK (`cmake`), ESP-IDF (`idf.py build`) ou `make` | la compilation échoue |
| 4. flash | RP2040 : copie de l’UF2 sur le lecteur `RPI-RP2`, ou `picotool load`. ESP32 : `idf.py flash` (`--port`). Linux : `scp` vers `--host user@board`. | le flashage échoue |

`--no-flash` s’arrête après la compilation.
