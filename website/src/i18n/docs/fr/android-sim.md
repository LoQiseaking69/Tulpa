# Simulation 3D et co-simulation

Tulpa Field embarque un moteur physique **MuJoCo** complet et une visionneuse 3D. Un programme Tulpa pilote un robot simulé via `cosim::`, exactement comme dans .RAV IDE sur ordinateur : même protocole, même API, mêmes programmes.

## L’onglet Sim

- **Choisissez un modèle** depuis le titre (ou le bouton cube) : les modèles inclus *cartpole*, *starter_model* et l’humanoïde *morty*, tout MJCF `.xml` de votre projet, ou **Import** depuis vos fichiers.
- **Glissez** pour orbiter, **deux doigts** pour déplacer, **pincez** pour zoomer, **double-touchez** pour cadrer le modèle.
- **▶ / ⏸** fait tourner la physique librement en temps réel ; **↺** réinitialise ; **✋** pousse le robot (en l’éloignant de la caméra) ; **real time / max speed** règle le rythme de la co-simulation.
- L’affichage tête haute montre le temps simulé, les fps et si un programme pilote le modèle.

## La co-simulation en trois lignes

⟦CODE 0⟧

Quand vous lancez un programme qui utilise `cosim::`, Tulpa Field charge son modèle, démarre le serveur de co-simulation sur le téléphone et bascule sur l’onglet Sim pour que vous puissiez regarder.

**Quel modèle ?** Dans l’ordre : le `"model"` d’un `ravide.json` à côté du programme (les espaces de travail .RAV IDE fonctionnent tels quels), sinon le premier MJCF `.xml` du dossier du programme, sinon le modèle ouvert dans l’onglet Sim.

## Ce que peut faire un programme

| Appel | Effet |
|------|--------|
| `sim.info()` | modèle, pas de temps, actionneurs (avec plages), articulations, capteurs, corps, images clés |
| `sim.reset(key)` | réinitialise sur une image clé (nom ou indice) et renvoie une observation |
| `sim.step(ctrl, n)` | définit les commandes, avance de `n` pas, observe |
| `sim.observe()` | `time qpos qvel ctrl act_force sensors com com_vel root_pos bodies contacts` |
| `sim.set_ctrl(ctrl)` · `sim.set_state(qpos, qvel)` | écrit les commandes / l’état |
| `sim.apply_force(body, f, torque)` | force et couple externes sur un corps |
| `sim.plot(name, v)` · `sim.log(text)` | graphique en direct / ligne de console côté simulateur |

## Exemples

- **Équilibre du chariot-pendule :** un contrôleur LQR équilibre un pendule et se rétablit après une poussée.
- **Morty — marche bipède :** Morty Mk II, un humanoïde à 24 actionneurs, marche sur votre téléphone. La bibliothèque `std/walker` planifie les pas, anticipe le centre de masse sur la référence de ZMP, fait osciller les pieds et résout les jambes ; des servos articulaires avec compensation de gravité suivent le tout. À l’arrêt, il garde l’équilibre grâce au point de capture. Arguments d’exécution : `20` (secondes, en marchant), `20 turn` (marcher en courbe), `20 push` (rester debout et encaisser des poussées). La pile comprend aussi un prédicteur de chutes informé par la physique, la liaison au régulateur FPGA et une machine de comportement.
- **Marche bipède, pas à pas :** les mêmes algorithmes de `std/walker` sans simulateur, avec des tracés en direct de la référence de ZMP, du CdM et du pied en oscillation.

Depuis la fiche ⓘ de l’onglet Sim, **New co-sim project for this model** crée un projet avec un `ravide.json` et un contrôleur de départ qui liste les actionneurs du modèle.

## Piloter plutôt un .RAV IDE de bureau

Dans **Settings → Co-simulation**, saisissez le `host:port` d’un serveur de co-simulation .RAV IDE sur votre réseau. Les programmes pilotent alors le modèle de bureau, affiché dans la vue 3D de .RAV IDE.
