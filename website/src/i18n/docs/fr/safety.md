# Prouver la sûreté

Tulpa comporte quatre types de limites de sûreté dans le langage, et trois façons de les vérifier.

| Limite | Écriture | Signification |
|---|---|---|
| Dimensions | `v: [m/s]`, `1[m] + 2[s]` | Une longueur n’est jamais ajoutée à une durée ni passée là où une vitesse est attendue. |
| Contrats | `require`, `ensure`, `assert` | Ce dont une fonction a besoin et ce qu’elle promet. |
| Invariants | `invariant` dans une structure ou sur une boucle | Ce qui reste vrai d’un objet, ou d’une itération à l’autre. |
| Enveloppes | `always cond else { ... }` | Ce qui reste vrai du système en marche, avec une action corrective. |

| Vérification | Quand | Couvre |
|---|---|---|
| À l’exécution | à chaque exécution : interpréteur, paquets, firmware natif et VM pour firmware | les entrées qui se présentent |
| `tulpa verify` | à la demande ; tests aléatoires avec réduction | les entrées qu’il génère |
| `tulpa prove` | à la demande ; statique | **toutes** les entrées autorisées par les clauses `require` |

## `tulpa prove`

⟦CODE 0⟧

⟦CODE 1⟧

⟦CODE 2⟧

Pour chaque fonction et méthode de structure, le prouveur rassemble des obligations :

| Obligation | Origine |
|---|---|
| `ensure ...` | chaque postcondition |
| `assert` | chaque assertion du corps |
| preserves invariant ... | chaque invariant de structure, pour chaque méthode |
| default fields satisfy invariant ... | chaque invariant de structure, pour un objet nouvellement créé |
| loop invariant holds on entry / is preserved | chaque `while ... invariant` |
| `f(): require ...` | les préconditions de chaque fonction appelée |
| divisor is never zero | chaque `/` et `%` |

et pour chaque machine à états : que tous les états soient atteignables, qu’aucune transition ne soit masquée par une transition antérieure non gardée sur le même événement, et quels états n’ont pas d’issue.

Chaque obligation reçoit l’une de quatre réponses :

- **proved** : elle tient pour toute entrée qui satisfait les clauses `require`.
- **refuted** : les tests ont trouvé un contre-exemple, qui est affiché. (Les constats sur les machines sont réfutés directement.)
- **unproved** : le prouveur n’a pas pu trancher, et les tests n’ont trouvé aucun contre-exemple.
- **skipped** : la fonction utilise quelque chose que le prouveur ne modélise pas (`try`/`catch`, tâches, règles réactives à l’intérieur d’une fonction).

Le code de sortie vaut 1 si quelque chose est réfuté. Avec `--strict`, il vaut aussi 1 si quelque chose reste non prouvé ou ignoré, ce qui fait de `tulpa prove --strict` une barrière de CI. `--json` imprime le rapport pour les outils ; le panneau Proofs de .RAV IDE s’en sert.

## Ce que le prouveur peut établir

Il exécute chaque fonction symboliquement, un chemin à la fois. Les nombres sont des expressions linéaires des paramètres et des champs. Chaque chemin porte des bornes pour chaque symbole et les faits linéaires issus des branches prises. Une obligation est prouvée quand sa négation est impossible sur tous les chemins.

Il gère :

- l’arithmétique linéaire sur les entiers, les flottants et les grandeurs (en SI) ;
- `if`/`elif`/`else`, `min`, `max`, `abs`, `clamp`, les comparaisons, `and`/`or`/`not` ;
- la division entière et le reste par des constantes ;
- les appels à d’autres fonctions (en ligne, ou résumés par leurs clauses `ensure` quand ils sont récursifs) ;
- les boucles : déroulées quand le nombre d’itérations est connu et petit, sinon via `invariant` ;
- les champs de structure via `self`, avec les invariants de la structure supposés à l’entrée.

Les résultats non linéaires (produits de deux variables, `sqrt`, `sin`) sont conservés sous forme d’intervalles bornés : les obligations qui dépendent de leur valeur exacte reviennent donc unproved.

**Hypothèses.** Les flottants sont traités comme des réels : l’arrondi n’est pas modélisé. Un paramètre sans annotation de type est traité comme un nombre. Les preuves portent sur la logique de la fonction ; elles ne couvrent ni le temps ni le comportement du matériel.

## Rendre le code prouvable

- Annotez les paramètres : `x: int`, `x: float`, `v: [m/s]`. Les faits sur les entiers sont exacts.
- Énoncez la précondition sur laquelle le code s’appuie. `limit(x, lo, hi)` nécessite `require lo <= hi`.
- Donnez aux boucles un `invariant` qui implique ce dont vous avez besoin après la boucle.
- Saturez avec `clamp`, `min` et `max` ; le prouveur suit chaque cas.

⟦CODE 3⟧

## Des garanties qui survivent au déploiement

- Chaque `require`, `ensure`, invariant, `assert` et `always` est compilé dans le firmware natif sous forme de vérification à l’exécution. Une violation appelle `tulpa_violation(msg)`, que vous pouvez redéfinir pour déclencher un arrêt d’urgence.
- Les dimensions sont vérifiées à la compilation du firmware.
- `tulpa deploy` lance d’abord le prouveur et refuse de compiler si une obligation est réfutée.
- Pour les propriétés au niveau du système sur différents ordres d’événements, utilisez `verify.explore` ([Simulation et vérification](simulation.md)).
