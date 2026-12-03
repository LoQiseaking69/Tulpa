# Le projet Morty

**Morty** est une réécriture de l’[humanoïde bipède Morty](https://github.com/LoQiseaking69/Morty) entièrement en Tulpa, et la meilleure référence de bout en bout pour voir à quoi ressemble une pile robotique complète dans le langage. **Morty Mk II** est livré dans Tulpa Field (Bibliothèque ▸ *Morty — bipedal walking*) : un humanoïde à 24 actionneurs, armure grise sur châssis noir, qui marche avec `std/walker` puis garde l’équilibre sur place. Le `workspace/morty/` de .RAV IDE (ou `Documents\RAV IDE` après une installation Windows) contient encore la première version, à 18 actionneurs et équilibre seul, jusqu’à sa synchronisation avec Mk II.

![Morty en équilibre dans le cosimulateur](../assets/img/screens/02_cosim.webp)

## Chaîne de commande

`main.rav` exécute toute la pile à **100 Hz**, avec la physique à 500 Hz :

⟦CODE 0⟧

La partie marche, c’est `std/walker` : un planificateur de pas (droit, latéral ou en virage à partir d’une consigne de vitesse, et qui finit pieds joints), la référence de ZMP qu’impliquent ces pas, le contrôleur à prévision de ZMP de Kajita avec des gains issus de l’équation de Riccati discrète, des trajectoires d’oscillation cycloïdales et une cinématique inverse analytique pour une jambe à lacet, roulis et tangage de hanche, genou, tangage et roulis de cheville. Les jambes sont des servos de position raides, la charge de gravité est anticipée sous la forme −Jᵀ·f à partir des efforts mesurés aux pieds, le bassin marche 6 cm plus bas qu’en position debout pour que les genoux ne se verrouillent jamais tendus, et les articulations de roulis de hanche s’opposent au roulis mesuré du tronc.

En parallèle tournent un modèle de CdM informé par la physique, entraîné en ligne, qui prévoit les chutes 0,3 s à l’avance, un bus de topics façon ROS (`/joint_states`, `/footstep`, `/disturbance`), des enveloppes de sécurité et une machine à états de comportement (`Standing` / `Walking` / `Bracing` / `Fallen`).

## De l’original à Tulpa

| Original | En Tulpa (`examples/morty/` dans Tulpa Field) |
|---|---|
| — | `lib/gait.rav` : le contrôleur de marche, construit sur `std/walker` (pas, prévision de ZMP, oscillation, CI de jambe), avec compensation de gravité et rétroaction sur le roulis du tronc. |
| Le PINN de `rospinn.py`, dont la perte de CdM était la moyenne de ses propres sorties | `lib/pinn.rav` : un modèle `nn::` de la dynamique du CdM entraîné en ligne sur les données du simulateur, plus un résidu du modèle du pendule inversé linéaire (`std/lipm`). Prévoit la marge du point de capture 0,3 s à l’avance. |
| La « perte » de RL de `rospinn.py`, `-log_prob.mean()` | `lib/policy.rav` et `train.rav` : un vrai PPO (`std/rl`, GAE, objectif tronqué) sur une observation de 80 composantes qui inclut la phase de marche. La politique produit un résidu au-dessus de l’un ou l’autre contrôleur ; `train.rav … walk` l’entraîne en marchant. |
| — | `lib/balance.rav` : contrôleur d’équilibre par point de capture (PD + stratégie cheville/hanche, dans le repère de cap du robot). |
| Topics ROS | `std/topics` : un bus publication/abonnement typé sur des signaux Tulpa, pour que les règles `when` / `always` puissent surveiller des topics. |
| `uart_comm.v` | `fpga/governor.rav` : un régulateur de couple RTL au cycle près (`std/rtl`) avec UART RX/TX 8N1, paquets vérifiés par CRC, écrêtage, limitation de pente et chien de garde. MGP v2 transporte 24 canaux (commandes de 51 octets). `fpga/testbench.rav` le vérifie au bit près contre `fpga/protocol.rav` et écrit un VCD. `fpga/legacy.rav` porte les modules CPU, FPGA et UART d’origine. |
| Le XML gEDA de `mortymb.py` | `board/motherboard.rav` : la carte en `std/eda`, avec ERC, un bilan de puissance en watts remonté à travers les régulateurs, une netlist et une BOM avec les coûts. |
| `main.py` (iverilog + rosrun) | `main.rav` : la chaîne complète ci-dessus. `models/morty.xml` est généré par `scripts/morty_model.py`. |

## Configurations d’exécution

Ouvrez le projet et choisissez-en une dans la liste des cibles :

| Configuration | Ce qu’elle fait |
|---|---|
| Morty — walking demo (sim) | Marche tout droit pendant 20 s en temps réel, puis s’arrête et reste debout. |
| Morty — walk a curve (sim) | Marche en courbe vers la gauche, se redresse et s’arrête. |
| Morty — push recovery (sim) | Reste sur place et se remet de poussées programmées. |
| Morty — hard shoves (sim) | Ajoute des poussées plus fortes que ce que chevilles et hanches peuvent absorber seules. |
| Morty — with learned policy | Ajoute le résidu PPO entraîné. |
| Train residual policy (PPO) | Entraîne contre les poussées le plus vite possible et enregistre dans `weights/`. |
| Train walking residual (PPO) | Entraîne en marchant, avec des poussées plus douces en chemin. |
| FPGA testbench (RTL → VCD) | Simule le régulateur et ouvre la forme d’onde. |
| Mainboard ERC / power / BOM | Vérifie la carte et écrit netlist, BOM et JSON dans `out/`. |
| Unit tests | `tulpa test tests/morty_test.rav`. |

`main.rav` accepte des arguments positionnels : les secondes de temps simulé, puis un mode (`walk`, par défaut ; `turn` ; ou `push`) et n’importe lesquels de `hard` (plus de pas en marche, poussées supplémentaires en mode push), `policy` (utiliser le résidu entraîné) et `nogov` (contourner le régulateur FPGA).

## Sans interface

⟦CODE 1⟧

⟦CODE 2⟧

La partie matérielle tourne sans simulateur :

⟦CODE 3⟧

L’exécution de marche ci-dessus est le cosimulateur embarqué de Tulpa Field piloté depuis l’hôte, avec MuJoCo 4.1. Les temps varient selon la machine.
