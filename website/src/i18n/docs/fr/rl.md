# Apprentissage par renforcement

`std/rl` contient les algorithmes d’apprentissage, les expériences et les outils de déploiement. `std/gym` contient les environnements : robots MuJoCo, environnements vectorisés, définition des récompenses, randomisation de domaine et curriculums.

⟦CODE 0⟧

## Algorithmes

| | Actions | Notes |
|---|---|---|
| `rl.PPO` | continues | Objectif de substitution écrêté, GAE calculé par flux d’environnement, bootstrap de la valeur aux limites de temps |
| `rl.SAC` | continues | Acteur gaussien écrasé par tanh, critiques jumeaux avec cibles de Polyak, température d’entropie automatique |
| `rl.TD3` | continues | Acteur déterministe, critiques jumeaux, lissage de la politique cible, mises à jour différées de l’acteur |
| `rl.DQN` | discrètes | Réseau cible, perte de Huber, décroissance ε-greedy, cibles Double DQN |

Les quatre partagent un même protocole d’agent : `explore`, `act`, `observe`, `ready`, `update`, `save`, `load`, `config`, `policy_net` et `export_onnx`. C’est pourquoi `rl.train`, `rl.evaluate`, les points de contrôle et l’export fonctionnent avec chacun d’eux. Les actions continues sont dans [-1, 1], et les environnements les projettent sur les plages des actionneurs. `rl.ReplayBuffer` est le replay d’expérience uniforme utilisé par les agents hors politique.

## Backends d’entraînement

`rl.make(algo, backend: "nn" | "jax" | "torch", ...)` choisit où s’exécutent les pas de gradient :

- **`nn`** (par défaut) entraîne dans le processus avec la différentiation automatique `nn::` de Tulpa. Il tourne partout où tourne Tulpa.
- **`jax` et `torch`** exécutent SAC, TD3 ou DQN dans un travailleur Python (`rl_backend.py`, lancé via `proc::`, en lignes JSON sur stdio), sur l’appareil que choisit le framework : CPU, CUDA, Metal ou TPU.
- **Ce qui reste dans Tulpa.** Avec les backends Python, le replay, l’exploration, les environnements et la journalisation restent dans Tulpa. Seuls les réseaux et les optimiseurs vivent dans le travailleur.
- **Inchangé.** `rl.train`, les points de contrôle (`<prefix>.jax.pkl` / `.torch.pkl`) et l’export ONNX fonctionnent exactement comme avec `nn`. L’export reconstruit la politique en `nn::MLP` à partir des poids du travailleur.

Les deux travailleurs sont testés sur les mêmes tâches que les agents natifs : le travailleur JAX avec TD3, le travailleur PyTorch avec SAC, TD3 et DQN, points de contrôle et export ONNX compris. Chaque mise à jour envoie son lot en JSON : attendez-vous donc à ce que les backends Python ne battent `nn` qu’avec de grands réseaux ou des GPU.

## Environnements

Les environnements parlent un protocole vectoriel : `num_envs`, `obs_dim`, `act_dim` ou `n_actions`, `reset_all()` et `step(actions)`, qui renvoie `{obs, rewards, dones, truncated, infos}`. Les environnements terminés se réinitialisent automatiquement, et l’observation finale d’un épisode se trouve dans `infos[i].final_obs` : la troncature par limite de temps est donc correctement bootstrappée.

### `gym.MujocoEnv`

`gym.MujocoEnv` tourne sur `std/mujoco`, en natif ou en co-simulation.

**Configuration**

| Option | Signification |
|---|---|
| `model` | Le fichier de modèle MuJoCo |
| `envs` | Nombre d’environnements. Le backend natif les fait avancer en parallèle. |
| `frame_skip` | Pas physiques par pas de contrôle |
| `max_steps` | Longueur maximale d’un épisode |

**Fonctions de la tâche**

| Option | Signification |
|---|---|
| `obs` | Fonction d’observation. Par défaut `qpos ++ qvel`. |
| `reward` | Un `gym.Reward` ou une simple fonction |
| `done` | Fonction de terminaison |
| `on_reset` | Appelée après chaque réinitialisation, pour des états initiaux personnalisés |
| `reset_key`, `reset_noise` | Image clé de réinitialisation, et bruit ajouté à l’état initial |

**De la simulation au réel**

| Option | Signification |
|---|---|
| `randomizer` | Randomisation de domaine appliquée à chaque réinitialisation (voir ci-dessous) |
| `obs_noise` | Bruit gaussien ajouté aux observations |
| `action_noise` | Bruit gaussien ajouté aux actions |
| `action_delay` | Latence de commande, en pas de contrôle |
| `curriculum` | Un `gym.Curriculum` ; les paramètres de son étape courante apparaissent dans `env.params` |

Utilitaires pour les fonctions de la tâche : `e.qpos(i)`, `e.qvel(i)`, `e.observe(i)`, `e.sensor(i, name)`, `e.body_pos(i, name)`, `e.time(i)`, `e.sim(i)`.

### Récompenses, randomisation et curriculums

- **`gym.Reward(terms: [[name, weight, fn(env, i, action)]])`** additionne des termes pondérés et en donne le détail dans `infos[i].reward_terms`.
- **`gym.Randomizer(rules)`** est la randomisation de domaine, appliquée à chaque réinitialisation.
  - Types de règles : `{"field": f, "scale": [lo, hi]}`, `{"field": f, "add": [lo, hi]}`, `"same": true` (un seul facteur pour tous les éléments) et `{"gravity": [[lo, hi] × 3]}`.
  - `field` est n’importe quel tableau du modèle MuJoCo exposé par `std/mujoco` : masses, inerties, frottement, amortissement, inertie de rotor, gains des actionneurs, bruit des capteurs, etc.
  - Chaque environnement a son propre modèle : chaque épisode voit donc une physique différente.
- **`gym.Curriculum(stages: [{name, params, until: fn(stats)}])`** progresse d’après les statistiques d’évaluation calculées pendant `rl.train`.

### `gym.MjxEnv` : simulation par lots sur GPU

`gym.MjxEnv` exécute le même modèle MJCF sur [MJX](https://mujoco.readthedocs.io/en/stable/mjx.html) ou, avec `engine: "warp"`, sur [MuJoCo Warp](https://github.com/google-deepmind/mujoco_warp), dans un processus travailleur. Tous les environnements avancent ensemble en un seul `mjx.step` compilé par jit et vectorisé par vmap, sur un GPU ou un TPU si JAX en trouve un, sinon sur le CPU. Il a la même interface d’environnement vectoriel que `gym.MujocoEnv` : `rl.train` et tous les agents fonctionnent donc avec lui sans modification.

⟦CODE 1⟧

| Option | Signification |
|---|---|
| `model` | Chemin MJCF. MJX ne lit pas l’URDF : convertissez d’abord. |
| `envs`, `frame_skip`, `max_steps` | Comme pour `gym.MujocoEnv` |
| `obs`, `reward`, `done` | Fonctions de la tâche, appelées sous la forme `f(env, i, ...)` |
| `reset_noise`, `seed` | Bruit de l’état initial et sa graine |
| `engine` | `"mjx"` (JAX, par défaut) ou `"warp"` (noyaux NVIDIA Warp) |
| `device` | Warp uniquement : `"cuda:0"`, `"cpu"`, ... (par défaut : CUDA s’il est présent, sinon le CPU) |
| `python` | Interpréteur avec `jax` et `mujoco-mjx`, ou `warp-lang` et `mujoco-warp`, installés (par défaut `python3`) |

- **Utilitaires.** `e.qpos(i)`, `e.qvel(i)` et `e.time(i)`. Les environnements terminés sont réinitialisés dans le travailleur, et `infos[i].final_obs` porte la dernière observation, comme avec `gym.MujocoEnv`.
- **Différences avec `gym.MujocoEnv`.** Pas de randomisation de domaine, de curriculum ni d’utilitaires capteurs ou corps, et pas de bruit ni de délai sur les observations ou les actions. Utilisez `gym.MujocoEnv` quand vous en avez besoin.
- **Quand c’est rentable.** MJX est conçu pour de grands lots sur un accélérateur. Sur CPU, ou avec quelques dizaines d’environnements, `gym.MujocoEnv(envs:)` est généralement plus rapide.
- **Vérifié face à MuJoCo natif.** Avec l’un ou l’autre moteur, les mêmes actions donnent les mêmes états que `gym.MujocoEnv` (à environ 1e-7 sur CPU), et SAC s’y entraîne (testé).
- **Warp sur CPU.** Warp compile ses noyaux à la première utilisation (quelques dizaines de secondes, mis en cache ensuite). Il est destiné aux GPU NVIDIA ; la voie CPU sert au développement et aux tests.

Installation : `pip install jax mujoco-mjx` (ou `"jax[cuda12]"` pour les GPU NVIDIA), ou `pip install warp-lang mujoco-warp` pour le moteur Warp.

### Autres environnements

- **`gym.VecEnv(make: fn(k), n)`** vectorise n’importe quel environnement simple (`reset()` / `step(action)`).
- **`gym.PendulumEnv`** (redressement, continu) et **`gym.CartPoleEnv`** (équilibre, discret) sont analytiques : ils tournent donc sans MuJoCo. Ils permettent de vérifier rapidement une configuration et de comparer des algorithmes.

## Expériences

`rl.train(agent, env, steps, experiment, eval_env, eval_every, eval_episodes, checkpoint_every, updates_per_step, curriculum, log_every, on_eval, success)` exécute la boucle : exploration, replay ou rollouts, mises à jour, évaluation, curriculum et points de contrôle. Il renvoie un résumé.

`rl.Experiment(name, root: "runs", config, seed)` donne à chaque exécution un répertoire :

⟦CODE 2⟧

- **Reproductibilité.** La graine pilote `nn::seed`, source de tous les nombres aléatoires de std/rl et std/gym : une exécution avec la même graine et le même code se reproduit à l’identique (testé).
- **Graphiques en direct.** Avec la télémétrie .RAV IDE active, chaque métrique numérique est aussi tracée en direct.
- **Évaluation.** `rl.evaluate(agent, env, episodes)` renvoie la moyenne et l’écart type du retour, la longueur moyenne des épisodes et le taux de réussite.

## Déploiement et passage de la simulation au réel

- **Dans Tulpa.** `rl.deploy(agent, act_space)` et `rl.load_policy(checkpoint_prefix, act_space)` donnent une `Policy` dont `action(obs)` renvoie des actions déterministes en unités d’actionneur, pour le programme du robot, un nœud `std/link` ou Tulpa Field.
- **ONNX.** `agent.export_onnx(path, {obs_mean, obs_std, act_low, act_high})` écrit un modèle ONNX (IR 8, opset 13) de la politique déployée, avec la normalisation des observations, l’écrasement tanh de SAC et la mise à l’échelle des actions. Il tourne dans ONNX Runtime, TensorRT, des nœuds ROS 2 et des runtimes mobiles. Le modèle exporté est vérifié avec `onnx.checker`, et ses sorties correspondent à celles de Tulpa à la précision float32 près (testé dans ONNX Runtime).
- **S’entraîner pour le transfert.** Entraînez avec une physique randomisée, du bruit sur les observations et les actions, et de la latence (`action_delay`), pour que la politique ne se surajuste pas à un seul simulateur.

## Non inclus

- **Entraînement JAX de bout en bout.** Avec `gym.MjxEnv`, les fonctions de récompense et d’observation tournent dans Tulpa et les états de chaque pas traversent la frontière du processus : la simulation est par lots, mais la boucle d’entraînement n’est pas fusionnée en un seul programme JAX.
- **Davantage d’algorithmes et de fonctionnalités.** Pas encore de replay prioritaire, de politiques récurrentes ni d’observations par images.
- **Import ONNX.** Export uniquement : les modèles entraînés ailleurs ne peuvent pas être rechargés.
