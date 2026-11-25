# Autonomie : planification, décisions et missions

`std/plan` donne à un programme Tulpa les briques d’une pile d’autonomie. Ce sont du Tulpa ordinaire, elles sont déterministes (le temps vient de `millis()`, si bien que les exécutions sous `--virtual-time` se répètent à l’identique), et chacune peut s’utiliser seule.

| Couche | Ce à quoi elle répond | API |
|---|---|---|
| Arbres de comportement | « Comment exécuter cette étape de façon robuste ? » | `Sequence`, `Selector`, `Parallel`, `Action`, `Condition`, décorateurs |
| Planification par objectifs (GOAP) | « Quelles actions atteignent cet objectif au moindre coût ? » | `Planner` |
| Décomposition de tâches (HTN) | « Comment cette grande tâche se découpe-t-elle ici en étapes ? » | `Domain` |
| Décisions par utilité | « Quel mode est le meilleur maintenant ? » | `choose` |
| Orchestration | « Poursuivre les objectifs par priorité, exécuter, surveiller, replanifier. » | `Mission` |

⟦CODE 0⟧

## Arbres de comportement

⟦CODE 1⟧

- Une action renvoie `plan.SUCCESS`, `plan.FAILURE` ou `plan.RUNNING`. `true` et `nil` valent succès, `false` vaut échec.
- `Sequence` et `Selector` mémorisent quel enfant était en cours. `ReactiveSequence` et `ReactiveSelector` repartent du premier enfant à chaque tick, si bien que les gardes restent actives.
- `Parallel(children, need)` réussit quand `need` enfants ont réussi.
- Décorateurs : `Invert`, `Succeed`, `Retry(child, n)`, `Repeat(child, n)`, `Timeout(child, 2[s])`, `Cooldown(child, 500[ms])`.
- `plan.run_tree(tree, bb, period, max_ticks)` fait des ticks jusqu’à ce que l’arbre se termine.
- `tree.snapshot()` renvoie `{kind, name, status, children}` pour les outils.

## Planification par objectifs

Les états du monde sont des dictionnaires. Une action a des préconditions, des effets et un coût. Une précondition est une valeur (qui doit être égale) ou un prédicat ; un effet est une valeur ou une fonction de l’ancienne valeur.

⟦CODE 2⟧

- `plan(state, goal)` renvoie la séquence de noms d’actions la moins coûteuse, `[]` si l’objectif est déjà atteint, ou `nil` s’il n’y en a aucune. La recherche est un A\* avec départage déterministe.
- `solve(state, goal)` renvoie aussi `{steps, cost, state, expanded}`.
- `max_nodes` (5000 par défaut) borne la recherche.

## Décomposition de tâches

⟦CODE 3⟧

Les méthodes sont essayées dans l’ordre d’ajout. `explain()` indique aussi quelle méthode a été choisie pour chaque tâche composée.

## Décisions par utilité

⟦CODE 4⟧

## Missions

Une `Mission` possède des objectifs avec des priorités. À chaque tick, elle choisit l’objectif non atteint le plus important, planifie pour lui, exécute le gestionnaire de l’étape courante, et replanifie quand une étape échoue, quand une étape n’est plus applicable, ou quand un objectif plus important devient actif.

⟦CODE 5⟧

- `tick(world)` renvoie `"idle"`, `"running"`, `"done"` ou `"stuck"`.
- `run(world, period, max_ticks)` fait des ticks jusqu’à ce qu’il ne reste plus rien à faire.
- `m.log` est un journal horodaté des plans, étapes, échecs et objectifs atteints. `m.status()` renvoie l’objectif courant, l’étape et le plan restant.
- Un objectif est abandonné après `max_failures` (3 par défaut) étapes échouées d’affilée.

`examples/autonomy` exécute les cinq couches : un robot de livraison dont la batterie faiblit en route, si bien que l’objectif de recharge passe avant la livraison, qui est replanifiée ensuite.

## Où cela tourne

`std/plan` utilise des dictionnaires et des fermetures : il tourne donc sur l’interpréteur, en paquets (`tulpa bundle`) sur ordinateurs et cartes Linux, et sur microcontrôleurs sur la [VM Tulpa pour firmware](embedded.md#the-whole-language-on-a-microcontroller) : `tulpa build --target rp2040` sur un programme qui l’importe produit un firmware (`std/plan` ajoute 64 Ko de flash). La VM tourne à la vitesse de l’interpréteur. Si la même carte a aussi besoin d’une boucle de contrôle à plusieurs kilohertz, placez le planificateur sur une carte et la boucle, compilée statiquement, sur une autre, et reliez-les avec [Tulpa Link](link.md).
