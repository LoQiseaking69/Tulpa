# Co-simulation

.RAV IDE exécute les programmes Tulpa en **lock-step** avec un modèle MuJoCo. Le programme Tulpa maîtrise le temps : chaque `sim.step(ctrl, n)` applique des commandes, avance la physique de `n` pas et renvoie une observation. Rien ne bouge entre deux appels : les boucles de contrôle sont donc déterministes et peuvent tourner plus vite que le temps réel.

## Un exemple complet

Un modèle de pendule à une articulation, `pendulum.xml` :

⟦CODE 0⟧

Un contrôleur PD en Tulpa, `hold.rav` :

⟦CODE 1⟧

Lancez-le dans l’IDE avec **▶ Run** (avec `pendulum.xml` chargé via **File ▸ Open Model…**), ou sans interface :

⟦CODE 2⟧

⟦CODE 3⟧

Le pendule se stabilise quelques degrés en dessous de 30°, car un contrôleur PD pur présente une erreur statique sous l’effet de la gravité. Ajouter un terme intégral, ou utiliser le `PID::new` intégré, comble l’écart. Dans l’IDE, la série `angle_deg` s’affiche en direct dans le panneau **Telemetry**.

## L’API `cosim::`

| Appel | Renvoie / fait |
|---|---|
| `cosim::connect()` | Se connecte à `$TULPA_COSIM` (défini par .RAV IDE). |
| `sim.info()` | `{timestep, gravity, nq, nv, nu, total_mass, actuators, joints, sensors, bodies, keys, ...}`. Chaque actionneur indique son `name`, `joint`, `ctrlrange`, `gear` et son adresse dans `qpos` / `qvel`. |
| `sim.reset(key?)` | Réinitialise (éventuellement sur une image clé nommée, par exemple `"stand"`) et renvoie une observation. |
| `sim.observe()` | Observation courante sans avancer. |
| `sim.step(ctrl, substeps)` | Applique `ctrl`, avance de `substeps` pas physiques et renvoie une observation. |
| `sim.set_ctrl(ctrl)` | Définit les commandes sans avancer. |
| `sim.set_state(...)` | Écrase `qpos` / `qvel`. |
| `sim.apply_force(body, f, torque)` | Applique une force et un couple externes à un corps. |
| `sim.plot(...)`, `sim.log(...)` | Envoie un point de graphique ou une ligne de journal à l’IDE. |
| `sim.call(method, params)` | Appelle une méthode personnalisée enregistrée sur le serveur. |
| `sim.close()`, `sim.addr()` | Ferme la session / affiche l’adresse du serveur. |

Les **observations** contiennent `time`, `qpos`, `qvel`, `ctrl`, `sensors` (une table du nom de capteur vers ses valeurs), `com`, `com_vel`, `bodies` et `contacts`.

## Vitesse et perturbations

- Le curseur de vitesse de la barre d’outils (ou le `realtime` d’une configuration) règle le rythme : `0` va aussi vite que possible, `1` est le temps réel, `2` est 2×, etc.
- Les boutons **Shove** sous la vue poussent un corps (arrière, avant, gauche, droite) pour tester le rejet de perturbations pendant l’exécution.
- La vue affiche la scène au sol avant le chargement d’un modèle et cadre chaque modèle automatiquement. Double-cliquez ou appuyez sur **⌖ Frame** pour recadrer.

## Protocole filaire

Le serveur parle du JSON délimité par des retours à la ligne sur TCP, un objet par ligne (UTF-8) :

⟦CODE 4⟧

Les méthodes intégrées sont `info`, `reset`, `observe`, `step`, `set_ctrl`, `set_state` et `apply_force`, plus toute méthode enregistrée avec `CoSimServer.register`. Le protocole étant si réduit, on peut brancher un autre moteur physique en implémentant les mêmes méthodes.

> [!NOTE]
> La co-simulation en lock-step valide la logique de contrôle face à un modèle physique. Elle n’établit pas que le modèle correspond au robot réel. Pour cette partie des tests, utilisez l’enregistrement et la relecture sur du vrai matériel.
