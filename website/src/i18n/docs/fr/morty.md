# Le projet Morty

.RAV IDE est livré avec **Morty**, une réécriture de l’[humanoïde bipède Morty](https://github.com/LoQiseaking69/Morty) entièrement en Tulpa. Il utilise toutes les bibliothèques de la 3.2 et constitue la meilleure référence de bout en bout de ce à quoi ressemble une pile robotique complète dans ce langage. Vous le trouverez dans `workspace/morty/`, ou dans `Documents\RAV IDE` après une installation sous Windows.

![Morty en équilibre dans le co-simulateur](../assets/img/screens/02_cosim.webp)

## Chaîne de contrôle

`main.rav` exécute toute la pile à **100 Hz**, avec la physique à 500 Hz :

⟦CODE 0⟧

À côté tournent un modèle de CdM informé par la physique, entraîné en ligne, qui prévoit les chutes 0,3 s à l’avance, un bus de topics façon ROS, des enveloppes de sécurité et une machine à états de comportement (`Standing` / `Bracing` / `Fallen`).

## De l’original à Tulpa

| Original | En Tulpa (`workspace/morty/`) |
|---|---|
| PINN de `rospinn.py`, dont la perte de CdM était la moyenne de ses propres sorties | `lib/pinn.rav` : un modèle `nn::` de la dynamique du CdM entraîné en ligne sur les données du simulateur, plus un résiduel issu du modèle du pendule inversé linéaire (`std/lipm`). Prévoit la marge du point de capture 0,3 s à l’avance. |
| La « perte » RL de `rospinn.py`, `-log_prob.mean()` | `lib/policy.rav` et `train.rav` : un vrai PPO (`std/rl`, GAE, objectif écrêté). La politique produit un résiduel au-dessus du contrôleur. |
| — | `lib/balance.rav` : contrôleur d’équilibre par point de capture (PD + stratégie cheville/hanche). |
| Topics ROS | `std/topics` : un bus pub/sub typé sur les signaux Tulpa, pour que les règles `when` / `always` puissent surveiller des topics. |
| `uart_comm.v` | `fpga/governor.rav` : un régulateur de couple RTL au cycle près (`std/rtl`) avec UART RX/TX 8N1, paquets vérifiés par CRC, écrêtage, limitation de rampe et chien de garde. `fpga/testbench.rav` le vérifie au bit près face à `fpga/protocol.rav` et écrit un VCD. `fpga/legacy.rav` porte les modules CPU, FPGA et UART d’origine. |
| XML gEDA de `mortymb.py` | `board/motherboard.rav` : la carte en `std/eda`, avec ERC, un budget de puissance en watts remonté à travers les régulateurs, une netlist et une nomenclature avec les coûts. |
| `main.py` (iverilog + rosrun) | `main.rav` : la chaîne complète ci-dessus. |

## Configurations d’exécution

Ouvrez le projet et choisissez-en une dans la liste des cibles :

| Configuration | Rôle |
|---|---|
| Morty — balance demo (sim) | 20 s d’équilibre en temps réel. |
| Morty — hard shoves (sim) | Ajoute des poussées au-delà des limites du contrôleur de base. |
| Morty — with learned policy | Ajoute le résiduel PPO entraîné. |
| Train residual policy (PPO) | Entraîne aussi vite que possible et enregistre dans `weights/`. |
| FPGA testbench (RTL → VCD) | Simule le régulateur et ouvre le chronogramme. |
| Mainboard ERC / power / BOM | Vérifie la carte et écrit netlist, nomenclature et JSON dans `out/`. |
| Unit tests | `tulpa test tests/morty_test.rav`. |

`main.rav` accepte des arguments positionnels : les secondes de temps simulé, puis l’un quelconque de `hard` (poussées supplémentaires), `policy` (utiliser le résiduel entraîné) et `nogov` (contourner le régulateur FPGA).

## Sans interface

⟦CODE 1⟧

⟦CODE 2⟧

La partie matérielle tourne sans simulateur :

⟦CODE 3⟧

Les sorties ci-dessus proviennent d’une vraie exécution sur Tulpa 3.2.0 avec MuJoCo 4.0.1. Les temps varient selon la machine.
