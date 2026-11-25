# Terminal Tulpa

L’onglet **Tulpa Terminal** du panneau inférieur est un REPL `tulpa` en direct, lancé dans le dossier du projet et ancré à côté de la console.

## Modes de saisie

| Vous tapez | Ce qui se passe |
|---|---|
| du code Tulpa | Évalué dans le REPL. Une saisie sur plusieurs lignes continue avec l’invite `...`. |
| `$ <args>` | Lance une commande `tulpa`, par exemple `$ check main.rav`, `$ verify lib/pinn.rav`, `$ graph main.rav`. |
| `! <cmd>` | Lance une commande shell (`$SHELL -c` sous Linux/macOS, `cmd /c` sous Windows). |
| `:clear` / `clear` / `cls` | Efface la vue. |
| `:restart` / `:reset` | Redémarre le REPL. |

Pendant qu’une tâche `$` ou `!` tourne, tout ce que vous tapez est envoyé à son entrée standard. Chaque tâche se termine par une ligne `── exit N`, verte pour 0 et rouge sinon.

## Depuis l’éditeur

Appuyez sur **Ctrl+Enter** dans l’éditeur pour envoyer la sélection courante au REPL. C’est un moyen rapide de tester une structure ou de vérifier une conversion d’unités sans lancer tout le programme.

⟦CODE 0⟧

Le REPL comprend aussi ses propres commandes : `:log`, `:reset` et `:quit`.
