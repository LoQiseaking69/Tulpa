# CLI sans interface et CI

Tout ce que l’IDE exécute peut aussi tourner sans écran : c’est ainsi que fonctionnent les tests et la CI de .RAV IDE lui-même.

## `tulpa_bridge`

Depuis une copie des sources, utilisez `python -m tulpa_bridge`. La version Windows installée fournit le même outil sous le nom `ravide-cli`, et `python main.py run|exec|doctor` est équivalent.

| Commande | Rôle |
|---|---|
| `run <script> --model <m.xml> [--realtime X] [--timeout S] [--quiet] [-- args...]` | Démarre un serveur de co-simulation pour le modèle, définit `TULPA_COSIM` et exécute le script en lock-step. `--realtime 0` (par défaut) va aussi vite que possible. |
| `exec <script> [-- args...]` | Exécute un programme Tulpa sans simulateur. |
| `doctor` | Fait le point sur la chaîne d’outils, la bibliothèque standard, MuJoCo, un autotest de co-simulation et le backend de rendu. |

⟦CODE 0⟧

⟦CODE 1⟧

`doctor` sort avec un code non nul si la chaîne d’outils ou l’autotest de co-simulation échoue. L’échec de la sonde de rendu n’est fatal qu’avec `--render`, car les runners de CI n’ont généralement pas de GPU.

## Exemple de job GitHub Actions

⟦CODE 2⟧

## Test rapide de l’IDE et captures d’écran

⟦CODE 3⟧

`ide_smoke.py` pilote le vrai IDE hors écran et enregistre des captures. Les images de cette documentation ont été produites ainsi.
