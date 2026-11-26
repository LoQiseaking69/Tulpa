# Guide du langage Tulpa

Tulpa est un langage à typage dynamique, orienté expressions. Il emprunte un vocabulaire proche de Python avec des blocs délimités par des accolades. Les instructions se terminent par un retour à la ligne ou par `;`.

## Bases lexicales

| Élément | Syntaxe |
|--------------|--------|
| Commentaires | `# line`, `// line`, `/* block */` |
| Entiers | `42`, `1_000_000`, `0xFF`, `0b1010` |
| Flottants | `3.14`, `1e-3` |
| Chaînes | `"text"` ou `'text'`, échappements `\n \t \\ \"` |
| f-strings | `f"x = {x}, hex = {n:#04x}, two dp = {v:.2f}"` |
| Booléens/nil | `true`, `false`, `nil` |
| Primes | `result'`, `x'` : n’ont de sens que dans les clauses `ensure` |

Un `(` ou un `[` en début de **nouvelle ligne** commence une nouvelle instruction. Il ne prolonge jamais un appel ou un indice de la ligne précédente.

## Variables

⟦CODE 0⟧

Affecter un nom jamais déclaré est une erreur. Cela attrape les fautes de frappe.

## Types

`int`, `float`, `str`, `bool`, `nil`, `list`, `dict`, `range`, `fn`, `task`, `quantity`, `signal`, les objets struct, les instances de machines, ainsi que les objets natifs (`GPIO`, `I2C`, `SPI`, `UART`, `PWM`, `Servo`, `PID`). Utilisez `type(v)` pour obtenir le nom du type.

- `int / int` est la division entière euclidienne (`7 / 2 == 3`, `-7 / 2 == -4`, `-7 / -3 == 3`). Elle va de pair avec `%`, de sorte que `a == b * (a / b) + a % b` est toujours vrai. Utilisez un opérande flottant pour obtenir un résultat flottant (`7.0 / 2 == 3.5`).
- `%` est le reste euclidien : il n’est donc jamais négatif. `**` est la puissance et associe à droite.
- Le dépassement d’entier est une erreur. Il ne reboucle jamais en silence.
- `str + anything` concatène.
- Valeur de vérité : `nil`, `false`, `0`, `0.0`, `""`, `[]` et `{}` sont faux. Tout le reste est vrai.

## Opérateurs (de la plus faible à la plus forte priorité)

`or ||` · `and &&` · `not` · `== != < <= > >= in not in` · `.. ..=` · `|` · `^` · `&` · `<< >>` ·
`+ -` · `* / %` · unaires `- ! ~` · `**` · appel / indice / `.field` / `.method()`

## Collections

⟦CODE 1⟧

**Méthodes de liste :** `push append pop insert remove extend clear contains index count first last sort
sorted reverse copy join slice map filter reduce each any all sum min max enumerate hex len`

**Méthodes de chaîne :** `upper lower strip lstrip rstrip split lines chars replace contains starts_with
ends_with find count join repeat format bytes is_digit is_alpha to_int to_float pad_left pad_right len`

**Méthodes de dictionnaire :** `get(k, default) set has remove keys values items copy clear update len`.
Si un dictionnaire contient une fonction sous une clé, `obj.key(args)` l’appelle, ce qui vous donne un modèle d’objet léger.

## Structures de contrôle

⟦CODE 2⟧

`break` et `continue` fonctionnent dans toutes les boucles, y compris les macros `simple_loop!` et `every!`.

## Fonctions

⟦CODE 3⟧

Les fonctions sont remontées (hoisting) : vous pouvez donc les appeler avant leur définition. Les fermetures capturent leur portée de définition par référence.

## Filtrage par motif

⟦CODE 4⟧

Les branches sont essayées dans l’ordre. Si aucune ne correspond, c’est une erreur d’exécution.

## Spécifications à la Hehner

Inspirées de *a Practical Theory of Programming* d’Eric Hehner. Dans cette théorie, une spécification est une expression booléenne portant sur l’état initial (`x`) et l’état final (`x'`).

⟦CODE 5⟧

- `require` : vérifiée une fois les arguments liés. Elle peut faire référence aux paramètres et à tout ce qui est dans la portée.
- `ensure` : vérifiée après l’exécution du corps.
  - `p` est la valeur initiale d’un paramètre et `p'` sa valeur finale.
  - `result'` est la valeur renvoyée.
- `invariant` : vérifié avant chaque test de boucle, y compris le dernier.
- Une violation est une erreur d’exécution qui cite le source de la clause, par exemple `postcondition violated in bump(): ensure x' == x + 1 (result' = 41)`.

## Erreurs

⟦CODE 6⟧

Les erreurs d’exécution non interceptées affichent la ligne et une trace d’appels, puis le programme quitte avec le code 70.

## Macros

| Macro | Rôle |
|-------|---------|
| `simple_loop!(n, { ... })` / `repeat!` | répète un bloc n fois |
| `every!(ms, { ... })` / `every!(ms, n, { ... })` | boucle à fréquence fixe. Elle ne dérive pas et, si le corps déborde, elle saute les ticks manqués au lieu d’essayer de rattraper. Renvoie le nombre de ticks |
| `time_execution!({ ... })` | exécute le bloc, affiche le temps écoulé et renvoie la valeur du bloc |
| `log_message!(msg)` | affiche un message horodaté |
| `println!(fmt, ...)`, `print!`, `format!` | formatage à la Rust : `{}` `{:?}` `{:.2}` `{:>8}` `{:08.3}` `{:#x}` `{0}` |
| `vec!(a, b, ...)` | construit une liste |
| `assert!(c)`, `assert_eq!(a, b)` | assertions |
| `dbg!(v)` | affiche une valeur sur stderr et la renvoie |
| `unwrap_or_default!(expr, default)` | `default` si `expr` échoue ou vaut `nil` |
| `define_test!(name, { ... })` | enregistre un test pour `tulpa test` |

Vous pouvez définir vos propres macros. Les arguments sont passés **par nom** : chaque fois que le corps utilise un paramètre, l’expression ou le bloc passé en argument est réévalué, dans la portée de l’appelant.

⟦CODE 7⟧

## Tâches

⟦CODE 8⟧

Les tâches s’exécutent de façon coopérative et dans un ordre déterministe. Une tâche s’exécute quand on l’attend, quand vous appelez `join_all()` ou à la fin du programme. Utilisez `every!` pour le travail périodique.


## Unités de mesure

Écrivez une unité entre crochets juste après un nombre, sans espace : `5[m]`, `0.5[m/s]`, `9.81[m/s^2]`, `90[deg]`, `2200[mAh]`. Une grandeur stocke sa valeur en SI et sa dimension, et retient l’unité dans laquelle elle a été écrite, pour l’affichage.

⟦CODE 9⟧

**Règles :**
- `+`, `-`, `%` et les comparaisons exigent des dimensions identiques. `*` et `/` combinent les dimensions ; `**` prend un exposant entier.
- Comparer à un `0` nu est toujours permis (`speed > 0`).
- `float(q)` est une erreur. Dites ce que vous voulez avec `.in("unit")` ou `.si`.

**Unités intégrées** (combinez-les avec `*`, `.`, `/` et `^n`) :

| Groupe | Unités |
|---|---|
| Longueur | `m km cm mm um nm in ft yd mi` |
| Masse | `kg g mg t lb oz` |
| Temps | `s ms us ns min h` |
| Courant, tension, résistance, charge | `A mA uA V mV kV ohm kohm Mohm C mAh Ah` |
| Unités de base | `K mol cd` |
| Angle | `rad deg rev` |
| Fréquence | `Hz kHz MHz rpm` |
| Force, énergie, puissance | `N kN J kJ Wh W mW kW` |
| Pression | `Pa kPa bar psi` |
| Vitesse, accélération | `kph mph gee` |

`C` est le coulomb, pas le degré Celsius. Les échelles de température à décalage ne sont pas modélisées ; utilisez `K`.

## Annotations de type

Les annotations sont facultatives et **vérifiées à l’exécution** :

⟦CODE 10⟧

| Annotation | Accepte |
|---|---|
| `any` | n’importe quoi |
| `int`, `float`, `str`, `bool`, `list`, `dict`, `range`, `task`, `nil` | ce type |
| `num` | `int` ou `float` |
| `fn` | une fonction ou un appelable |
| `quantity` | toute grandeur |
| `signal` | un signal |
| `[unit]` | une grandeur de cette dimension |
| un nom de struct ou de machine, ou un type de périphérique comme `GPIO` | une instance de celui-ci |
| l’un des éléments ci-dessus suivi de `?` | ce type, ou `nil` |

Les champs de struct acceptent les mêmes annotations.

## Arguments nommés et le pipe

⟦CODE 11⟧

## Structs

⟦CODE 12⟧

- **Construction :** positionnelle (`Motor(12)`), par mots-clés (`Motor(pin: 12)`) ou mixte.
- **Invariants :** vérifiés après la construction, après chaque appel de méthode et après chaque écriture de champ. Une écriture de champ qui casse un invariant est **annulée** avant que l’erreur soit levée.
- **Surcharge d’opérateurs :** `op_add op_sub op_mul op_div op_mod op_eq op_cmp`. `op_cmp` renvoie un nombre négatif, nul ou positif. `2 * v` et `1 + v` essaient d’abord `op_rmul`/`op_radd`, puis se rabattent sur `op_mul`/`op_add`.
- **Réflexion :** `Type.fields()` et `Type.name()`.

## Interfaces

⟦CODE 13⟧

- Une interface liste des signatures de méthodes sans corps. Un type de retour avec unité comme `-> [K]` fait partie du contrat.
- `struct S impl A, B` est vérifié lorsque `S` est défini. Les méthodes manquantes, un mauvais nombre de paramètres et des unités de retour discordantes sont des erreurs.
- Un nom d’interface sert de type de paramètre. `implements(x, "Probe")` teste la conformité à l’exécution.
- Les interfaces sont exportées depuis les modules comme n’importe quel autre nom. Les interfaces de pilotes standard se trouvent dans `std/driver` (voir le [SDK des pilotes](drivers.md)).

## Machines à états

⟦CODE 14⟧

Comment les transitions sont choisies et exécutées :
- Les transitions de l’état courant sont essayées dans l’ordre, puis les transitions globales. La première dont la garde passe se déclenche.
- Un événement défini par la machine l’emporte toujours sur une méthode utilitaire du même nom. Les exceptions sont `send`, `can`, `is`, `in_state` et `events`.
- Une transition vers un état inconnu est une **erreur de syntaxe**.

## Signaux et règles réactives

⟦CODE 15⟧

`when` est **déclenché sur front** : le corps s’exécute quand la condition passe de faux à vrai, et le `else` facultatif s’exécute quand elle redevient fausse. Une règle est réévaluée :
- lors de son enregistrement
- après chaque changement de signal, affectation de variable, appel de périphérique et transition de machine à états
- à chaque tick de `every!`

Si des règles continuent de se redéclencher mutuellement pendant 100 tours, c’est signalé comme une erreur.

## Enveloppes de sûreté

⟦CODE 16⟧

Un moniteur `always` est vérifié aux mêmes points que les règles `when`.
- Sans `else`, une violation est une erreur d’exécution qui nomme la clause : `safety envelope violated: always ...`.
- Avec un gestionnaire `else`, celui-ci s’exécute une fois par violation. Il se réarme quand la condition redevient vraie.

Les moniteurs s’exécutent *après* l’action qui a causé la violation : placez donc l’action corrective (arrêt, arrêt d’urgence, écrêtage) dans le gestionnaire.

## Vérification pilotée par les contrats

⟦CODE 17⟧

`check` génère des arguments à partir des annotations des paramètres : entiers, flottants, booléens, chaînes, listes ou grandeurs dans l’unité annotée. Il ne garde que les jeux d’arguments qui satisfont tous les `require`, puis appelle la fonction. Toute violation de `ensure`, erreur de type ou plantage compte comme un échec, et l’entrée fautive est **réduite** vers le plus petit contre-exemple. La génération utilise une graine par fonction : les résultats sont donc reproductibles.

`tulpa verify file.rav [--trials=N]` ne charge que les définitions d’un fichier, lance `check` sur chaque fonction qui a un `ensure` ou une annotation de retour, et quitte avec le code 1 si l’une échoue.

`tulpa prove file.rav` va plus loin : il prouve les clauses `ensure`, les assertions, les invariants de structs et de boucles, les préconditions d’appel et les diviseurs non nuls pour **toutes** les entrées quand il le peut, et teste le reste. Voir [Prouver la sûreté](safety.md).

## Modules

⟦CODE 18⟧

- Les chemins sont résolus par rapport au fichier qui importe.
- Chaque module s’exécute une fois et est mis en cache.
- Les chemins introuvables à côté du fichier qui importe sont cherchés dans le chemin des bibliothèques (`$TULPA_PATH`, le `lib/tulpa` installé, le `stdlib/` de l’arborescence des sources). Ainsi, `import "std/rtl"` fonctionne de n’importe où. Voir le [guide des bibliothèques](libraries.md).
- Les noms qui commencent par `_` restent privés.
- Un import circulaire est une erreur.


## Règles temporelles

⟦CODE 19⟧

- `when cond for D` : le corps se déclenche une fois que la condition est restée vraie sans interruption pendant la durée `D`. Si la condition retombe avant, le minuteur est remis à zéro.
- `after trigger within D ensure response [else { handler }]` : s’arme à chaque front montant de `trigger`. Elle est satisfaite dès que `response` est vraie. Si `D` s’écoule d’abord, le gestionnaire s’exécute ; sans gestionnaire, le programme s’arrête avec une erreur `deadline missed`.
- Les durées acceptent des grandeurs de temps (`250[ms]`) ou des secondes simples.

Les règles temporelles sont réévaluées au fil du temps. Dès qu’une règle de ce type est enregistrée, les attentes sont découpées et revérifient les règles toutes les 2 ms, et chaque tick de `every!` les vérifie aussi.

**Horloge virtuelle.** `--virtual-time`, ou `sim::virtual_time(true)` depuis un script, remplace l’horloge réelle par une horloge simulée :
- `sleep`, `sleep_ms`, `every!` et `sim::advance(dur)` la font avancer instantanément.
- Avec des règles temporelles enregistrées, elle avance par pas de 1 ms.
- `millis()` la lit. Elle démarre à 0 : les exécutions sont donc reproductibles.

La logique temporelle s’exécute alors de façon déterministe et rapide dans les tests. `sim::gpio_input`, `sim::i2c_set` et `sim::uart_feed` comptent comme des événements externes : les règles les voient donc immédiatement.

## Niveaux d’exécution

1. **Interpréteur.** Exécute tout.
2. **VM à bytecode.** À son premier appel, chaque fonction est compilée en bytecode à pile avec des emplacements locaux résolus, puis exécutée avec des chemins rapides int/float. Elle est 4 à 5 fois plus rapide que l’interpréteur et activée par défaut.
   - Les fonctions qui utilisent des fermetures, des définitions imbriquées, `match`, `try`, des macros ou la déstructuration restent sur l’interpréteur.
   - Les deux niveaux partagent les valeurs, contrats, types et traces d’erreur.
   - `tulpa bytecode file.rav` montre le bytecode de chaque fonction, ou la raison pour laquelle elle reste interprétée.
   - `--no-vm` ou `TULPA_NO_VM=1` désactive la VM.
3. **Code natif.** `tulpa build file.rav [--target T] [-o out]` compile via LLVM et écrit un en-tête C avec les prototypes et la disposition des structs. `tulpa emit-llvm` affiche plutôt l’IR. Il faut clang 14 ou plus récent : `$TULPA_CLANG` s’il est défini, sinon `clang`, sinon le `clang-N` le plus récent du PATH. Les ESP32, S2 et S3 nécessitent le clang d’Espressif.

   **Ce qui se compile en natif (3.3) :**
   - nombres, booléens, grandeurs avec unités, littéraux de chaîne, tableaux de taille fixe
   - structs avec invariants, méthodes et interfaces
   - `GPIO`/`I2C`/`SPI`/`UART`/`PWM`/`Servo`
   - machines à états, moniteurs `always`
   - `every!` et `repeat!`
   - contrats, arguments par défaut et nommés
   - `match` sur des nombres, intervalles, alternatives, liaisons et gardes
   - `print` avec f-strings et spécificateurs de format
   - code de programme de premier niveau

   **Sorties :**
   - `--target sim|linux --exe` lie un exécutable autonome.
   - Les cibles firmware (`rp2040`, `esp32*`, `cortex-m*`, `riscv32`) produisent un fichier objet pour le SDK de la carte.
   - `tulpa new <dir> --board B` génère l’ossature d’un projet firmware complet.

   **La sémantique correspond à celle de l’interpréteur :**
   - `/` et `%` entiers sont euclidiens.
   - Le dépassement d’entier, la division par zéro et les bornes des tableaux sont vérifiés.
   - Les erreurs de périphérique reprennent les messages de l’interpréteur.
   - `require`, `ensure`, les invariants, `assert` et `always` appellent `tulpa_violation(msg)`. C’est un symbole faible : sur un hôte, il affiche le message et interrompt le programme ; sur une carte, il appelle `tulpa_hal_panic`. Redéfinissez-le pour déclencher un arrêt d’urgence.

   **Unités :**
   - Les dimensions sont vérifiées à la compilation : `d + t` avec une longueur et un temps est donc rejeté.
   - Le code généré travaille en doubles SI. À la frontière C, les valeurs passent dans l’unité déclarée.
   - Le `print` natif affiche les unités SI, sauf si la valeur est affichée via `.to("unit")`.

   Les dictionnaires, fermetures, `try`, tâches, signaux et règles `when` sont hors du champ du compilateur statique. Un programme qui les utilise peut tout de même être livré : sur une cible microcontrôleur, `tulpa build` l’exécute sur la VM Tulpa pour firmware, et sur les cibles bureau et Linux, `tulpa bundle` (ou `tulpa build --exe`, qui s’y rabat) produit un exécutable autonome avec tout le langage. Les fonctions ignorées sont listées avec la raison. La liste complète des cibles, les couches du runtime et le guide de portage du HAL se trouvent dans [Cibles natives et embarquées](embedded.md).

## Prise en charge des éditeurs

`tulpa lsp` parle le Language Server Protocol sur stdio et fournit :
- des diagnostics : erreurs de syntaxe, incohérences d’unités entre grandeurs constantes, et noms jamais définis avec des suggestions « vouliez-vous dire »
- le survol : signatures de fonctions avec types et contrats, champs et invariants de structs, états et événements de machines, dimensions d’unités
- la complétion : mots-clés, fonctions intégrées et symboles du document ; noms d’unités dans `[...]` ; méthodes après `.`
- les symboles du document et l’accès à la définition

La configuration pour VS Code et Neovim se trouve dans `editors/`.

## Bibliothèque standard (globales)

- **E/S :** `print(...)`, `input(prompt)`, `read_file`, `write_file`, `append_file`
- **Conversion :** `str int float bool repr type list dict`
  - `int("0x1F")` analyse l’hexadécimal et `int("101", 2)` accepte une base.
- **Maths :** `abs min max sum round floor ceil sqrt pow exp log log10 sin cos tan asin acos atan atan2 hypot radians degrees clamp lerp`
  - Constantes : `PI TAU E HIGH LOW`.
- **Séquences :** `len range map filter reduce sorted reversed enumerate zip any all keys values items`
- **Octets et bits :** `hex bin ord chr bytes decode int_from_bytes(list, "big"|"little", signed) int_to_bytes(n, len, order)`, `n.bit(k)`
- **Temps :** `sleep(s) sleep_ms(ms) millis() micros() now()`
- **Aléatoire :** `random() randint(a, b) choice(xs)`
- **Divers :** `format(v, spec)`, `error(msg)`, `exit(code)`, `join_all()`, `ARGS` (les arguments du script)
- **2.0 :** `quantity(v, unit)`, `signal(v, capacity)`, `derive(fn)`, `check(fn, trials)`

## Modules

Tout est intégré. `use gpio::GPIO` est accepté, pour la lisibilité et pour que les scripts écrits pour d’autres ébauches de Tulpa fonctionnent encore, mais ce n’est pas obligatoire.

- `math::pi`, `math::sqrt`, … (`math::` est un alias des globales)
- `time::millis`, `time::sleep`
- `kin::velocity(v0, a, t)`, `kin::position(x0, v0, a, t)`, `kin::acceleration(dv, t)`, `kin::time_of_flight(v, deg)`, `kin::range(v, deg)`, `kin::max_height(v, deg)`
- `kin::fk2(l1, l2, θ1, θ2)` renvoie `[x, y]`. `kin::ik2(l1, l2, x, y, elbow_up=false)` renvoie `[θ1, θ2]`. Les angles sont en degrés.
- `GPIO::new`, `I2C::new`, `SPI::new`, `UART::new`, `PID::new`, `sim::*` : voir le [guide des périphériques](device_integration.md)

## CLI

⟦CODE 20⟧

Codes de sortie : 0 signifie succès, 1 que des tests ont échoué, 2 une erreur d’utilisation, 65 une erreur de syntaxe et 70 une erreur d’exécution.
