# Processus et sous-processus

`proc::` démarre et contrôle des processus du système d’exploitation. `std/proc` ajoute par-dessus la supervision, des pools de travailleurs et des travailleurs à passage de messages.

⟦CODE 0⟧

## Exécuter jusqu’au bout

Les appels sont `proc::run(cmd, args, opts)`, `proc::shell(line, opts)` (via `/bin/sh -c` ou `cmd /C`) et `proc::pipeline([[cmd, args], ...], opts)`. Un pipeline relie ses étapes par de vrais tubes du système.

Le résultat est un dictionnaire avec ces clés :
- `code` est le code de sortie. Il vaut `nil` si un signal a tué le processus.
- `signal` est le signal qui l’a tué, sous Unix uniquement.
- `ok` est vrai pour un code de sortie 0 sans dépassement de délai.
- `timed_out`, `stdout`, `stderr`, `duration` (en secondes), `pid` et `truncated`.
- Un résultat de pipeline contient aussi `codes`, un code de sortie par étape.

| Option | Signification |
|---|---|
| `cwd`, `env` (dictionnaire), `clear_env` | Répertoire de travail et environnement. `clear_env` ne garde que `PATH`. |
| `stdin` | Chaîne ou octets transmis à l’enfant |
| `timeout` | Secondes ou une durée. L’enfant est tué quand elle est écoulée. |
| `check` | Lève une erreur si ce n’est pas `ok` |
| `capture` (vrai par défaut), `merge_stderr`, `text` (vrai par défaut), `max_output` (16 Mio par flux par défaut) | Gestion de la sortie |
| `limits: {cpu: [s], memory: bytes, files: n, procs: n}` | Limites de ressources fixées avec `setrlimit` dans l’enfant avant `exec` (Unix) |

La sortie est vidée par des threads d’arrière-plan dans des tampons bornés. Un enfant très bavard ne peut ni se bloquer sur un tube plein, ni épuiser la mémoire.

## Processus actifs

`proc::start(cmd, args, opts)` renvoie un `Process`. Il accepte les options ci-dessus plus `interactive: true`, qui garde stdin ouvert en écriture. (La fonction ne s’appelle pas `spawn`, car `spawn` est le mot-clé Tulpa des tâches.)

| Méthode | |
|---|---|
| `pid() cmd() running() elapsed()` | Identité et cycle de vie |
| `poll()` | Code de sortie, ou `nil` pendant l’exécution. Une mort par signal donne `-signal`. |
| `wait(timeout)` | Le dictionnaire de résultat, ou `nil` si le processus tourne encore à l’expiration de `timeout` |
| `read()`, `read_stderr()` | Nouvelle sortie depuis la dernière lecture, sans bloquer |
| `read_line(timeout)` | Ligne suivante de stdout |
| `write(data)`, `close_stdin()` | stdin brut |
| `send(obj)`, `recv(timeout)` | Passage de messages en lignes JSON |
| `terminate()`, `kill()`, `signal(n)` | SIGTERM, SIGKILL, n’importe quel signal. Sous Windows, tout sauf 0 termine le processus. |
| `shutdown(grace)` | Ferme stdin et attend un peu, puis SIGTERM, puis SIGKILL après `grace`. Renvoie le résultat. |

Un `Process` abandonné alors qu’il tourne encore est tué et récupéré : aucun orphelin ne reste. `proc::tulpa(script, args, opts)` exécute un programme Tulpa dans un interpréteur enfant (le même binaire) et renvoie un `Process`.

## Introspection

`proc::native(package, program)` trouve, pour cette machine, le build natif de `program` d’un paquet installé (voir [builds par plateforme](packages.md#per-platform-native-builds)) ; `proc::platform()` inclut `target`, le nom `<os>-<arch>` utilisé par les paquets.

Les fonctions sont `proc::pid() ppid() cwd() env(name, default) environ() which(name) platform() native(package, program)`. `platform()` renvoie `{target, os, family, arch, can_spawn, signals, limits, cpus}`.

## Politique des processus

Chaque démarrage de processus est vérifié face à une politique propre à chaque interpréteur :

⟦CODE 1⟧

- **Durcissement uniquement.** Les listes d’autorisation sont intersectées, les listes `deny` s’allongent, `enabled` et `shell` ne peuvent qu’être désactivés, et `max_spawns` ne peut que diminuer. Le code exécuté plus tard ne peut pas assouplir la politique.
- **`TULPA_PROC=deny`** désactive la création de processus pour toute une exécution. **`TULPA_PROC=noshell`** désactive seulement `proc::shell`.
- **Les hôtes qui intègrent Tulpa** (Tulpa Field, bacs à sable) appellent `tulpa::proc::restrict(enabled, allow)` avant d’exécuter du code utilisateur.
- **iOS** ne peut pas démarrer de processus : `can_spawn` y vaut donc `false`.

Les limites de ce qu’un programme autorisé peut faire une fois lancé viennent du système : les `limits` de ressources, et le conteneur ou l’utilisateur sous lequel tourne le processus. La politique décide *si* un programme peut démarrer. Ce n’est pas un bac à sable pour ce que fait le programme.

## `std/proc`

⟦CODE 2⟧

- **Politiques de redémarrage de `Supervisor` :** `always`, `on-failure` ou `never`. Le superviseur abandonne un enfant après `max_restarts` redémarrages dans `window`. Les délais de redémarrage croissent en `backoff · 2ⁿ`, jusqu’à `max_backoff`. Définissez `on_event(name, event, detail)` pour observer `started`, `exited`, `gave_up` et `stopped`.
- **`Pool`** exécute au plus `size` processus à la fois et renvoie leurs résultats dans l’ordre.
- **`Worker`** est un enfant de longue durée avec requête/réponse en lignes JSON et un `timeout` de réponse.

## Plateformes prises en charge

| | Linux | macOS | Windows | Android | iOS |
|---|---|---|---|---|---|
| run / start / pipeline | oui | oui | oui | oui (bac à sable de l’app) | non |
| signaux, `limits` | oui | oui | non | oui | non |

## Exécution distante via Tulpa Link

Un nœud peut exécuter des programmes pour des pairs authentifiés. `serve_exec` expose `/proc/<node name>/{run,start,poll,kill}`, et `sp.Remote` les appelle :

⟦CODE 3⟧

`serve_exec(node, allow, keys, timeout, max_output, limits, env)` :

| Option | Signification |
|---|---|
| `allow` | Obligatoire. Programmes que les pairs peuvent exécuter, en correspondance exacte : un nom simple est résolu via le `PATH` de ce nœud, un chemin doit être listé tel qu’il sera envoyé. |
| `keys` | Clés publiques (hex) autorisées à appeler. `nil` autorise tout pair accepté par la politique de confiance du nœud. |
| `timeout` | Borne supérieure d’une exécution ou d’un job, en secondes. Les requêtes peuvent demander moins, pas plus. |
| `max_output`, `limits` | Plafond de sortie et limites de ressources, comme pour `proc::run` |
| `env` | Environnement des programmes. Défini ici uniquement. |

Ce qu’il impose :

- **Authentification.** Il refuse de démarrer si le nœud n’a pas `security: "required"` : chaque requête arrive donc via Noise et porte la clé vérifiée de l’appelant.
- **Autorisation.** Chaque requête est vérifiée face à `keys` et `allow`, et consignée dans le `log` du serveur renvoyé (pair, clé, programme, heure).
- **Aucun environnement venant des pairs.** Les pairs peuvent passer `args`, `cwd` et `stdin`, mais pas `env` : des variables comme `LD_PRELOAD` leur permettraient d’exécuter du code que la liste d’autorisation n’admet pas.
- **Propriété des jobs.** Un job lancé par une clé ne peut être interrogé ou tué que par cette clé, et il est tué à l’échéance de son délai.

Autoriser un shell ou un interpréteur (`sh`, `python3`) permet aux pairs autorisés d’exécuter n’importe quoi : limitez donc `allow` aux programmes voulus. La politique des processus (`proc::restrict`) s’applique toujours par-dessus.
