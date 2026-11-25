# Opérations de flotte et ROS 2

`std/fleet` est la partie robot des opérations de flotte sur Tulpa Link. `std/ros2` relie Tulpa aux systèmes ROS 2 existants. Tous deux gardent le contrôle et la télémétrie hors de toute chaîne : un robot n’attend jamais une blockchain.

## `std/fleet`

⟦CODE 0⟧

⟦CODE 1⟧

[`examples/fleet_ops`](../examples/fleet_ops/main.rav) exécute tout cela sur le réseau simulé.

### Commandes

Une commande est une [enveloppe DePIN](depin.md#envelopes) de type `command`, signée par une clé d’opérateur :

⟦CODE 2⟧

L’agent refuse une commande dès que l’une de ces conditions est vraie :

- la signature est invalide, ou le signataire n’est pas un opérateur configuré
- la commande vise un autre robot
- `seq` n’est pas supérieur au dernier de cet opérateur (protection contre le rejeu)
- elle a expiré (horloge murale, en ms ; `Console.ttl` vaut 5 s par défaut)
- l’opérateur n’a ni capacité portant le nom de la commande, ni `*`

Chaque décision est consignée dans `agent.log` : heure, opérateur, commande, résultat et motif.

### Arrêt d’urgence et sécurité intrinsèque

- **Arrêter.** `estop` est accepté de **n’importe quel** opérateur configuré, quelles que soient ses capacités. Arrêter ne doit jamais exiger plus de droits que voir le danger.
- **Verrouillage.** L’arrêt est verrouillé. `on_estop(reason)` s’exécute une fois par arrêt. Tant que le robot est arrêté, toute commande sauf `estop.clear` est refusée.
- **Déverrouillage.** Déverrouiller exige la capacité `estop.clear`.
- **Perte de supervision.** `agent.tick()` arrête le robot si aucun `/fleet/heartbeat` n’est arrivé dans le délai `failsafe_after`. L’arrêt reste verrouillé jusqu’à ce qu’un opérateur le lève.
- **Le matériel d’abord.** `on_estop` est l’endroit où le matériel passe en sécurité : variateurs désactivés, freins serrés. Combinez-le avec des enveloppes `always` sur des signaux locaux pour que le robot s’arrête aussi sur ses propres mesures, sans le réseau. Voir [Prouver la sûreté](safety.md).

L’agent publie `{robot, stopped, reason, t}` sur `/fleet/<robot>/status` à chaque `status_period`.

## `std/ros2`

⟦CODE 3⟧

Tulpa Link reste le middleware natif. ROS 2 est un adaptateur en bordure :

- Le pont est `stdlib/ros2_bridge.py`. Il dialogue avec Tulpa en lignes JSON via un processus `proc::`, la politique des processus s’applique donc.
- Il convertit les messages avec `rosidl_runtime_py` : tout type de message ou de service installé fonctionne sans code généré.
- Il nécessite un environnement ROS 2 chargé (Humble, Jazzy ou Rolling).
- `command:` remplace le processus du pont. La suite de tests utilise un substitut qui parle le même protocole.

| Requête | Événement |
|---|---|
| `{op: "subscribe", topic, type, depth}` | `{ev: "msg", topic, msg}` |
| `{op: "publish", topic, type, msg}` | |
| `{op: "call", service, type, request, id}` | `{ev: "reply", id, response}` |
| `{op: "shutdown"}` | `{ev: "ready", distro}` au démarrage, `{ev: "error", error}` |

## MuJoCo

Les programmes de flotte et DePIN tournent face à des robots simulés dans le même processus. Voir [Simulation de robots avec MuJoCo](robotics.md) et [Simulation](simulation.md).
