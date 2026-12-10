# Tulpa AI

Tulpa AI est la plateforme agentique des développeurs Tulpa : un assistant IA qui écrit, corrige et explique du code Tulpa, et vérifie ce qu’il écrit avec la vraie chaîne d’outils `tulpa` avant de répondre. Il est en **aperçu public** : le chat est gratuit pour tous dans le [chat web](https://tulpa-api-production.up.railway.app), et Pro ajoute l’agent, les outils et un serveur MCP. Les apps Android et iOS sont des préversions.

> [!NOTE]
> Tulpa AI est une app distincte de [Tulpa Field](android.md). Tulpa Field est un IDE hors ligne qui exécute Tulpa sur votre téléphone ; Tulpa AI est un assistant qui vous aide à l’écrire.

## Ce qu’il sait faire

| Tâche | Ce qui se passe |
|---|---|
| **Écrire** | Génère des programmes, des pilotes, des machines à états et des missions en Tulpa idiomatique. |
| **Corriger** | Prend votre code et un diagnostic du compilateur, et renvoie une version qui passe `tulpa check`. |
| **Expliquer** | Parcourt le code et les fonctionnalités du langage : unités, contrats, machines, signaux, enveloppes de sécurité. |
| **Documenter** | Rédige des commentaires de documentation et des notes d’usage pour du code existant. |
| **Mode agent** | Planifie une modification, exécute `tulpa check`, `run`, `test` et `prove` dans un bac à sable, corrige d’après les diagnostics et vous présente un diff à approuver. |

Les apps embarquent un pack de connaissances construit à partir de cette documentation, des exemples et de la bibliothèque `std/`, pour que l’assistant cite la bonne API. Il connaît aussi .RAV IDE, Tulpa Field et TulpaTutor.

## Comment le modèle est construit

Le modèle Tulpa AI est spécialisé sur des exemples de chat et d’agent générés par la chaîne d’outils Tulpa elle-même. Chaque exemple d’entraînement repose sur de vraies sorties de `tulpa check` et `tulpa run` : des programmes qui compilent et produisent le résultat annoncé, de vraies erreurs de compilation et leurs corrections, des explications, de la documentation et des trajectoires d’utilisation d’outils en plusieurs étapes.

L’entraînement suit un ordre fixe :

1. Faire passer l’examen au modèle de départ.
2. L’affiner sur les données Tulpa.
3. Faire passer le même examen au nouveau modèle.
4. Ne mettre le nouveau modèle en service que si son score global dépasse celui du modèle actuel.

Une nouvelle version ne peut donc pas rendre l’assistant moins bon en Tulpa que la précédente.

## L’examen

Chaque modèle est noté par le vrai compilateur `tulpa`, pas par un autre modèle :

| Section | Mesure |
|---|---|
| Connaissances | Questions vérifiées par le compilateur sur le langage et ses bibliothèques |
| Génération de code | pass@1 sur des tâches exécutables : le programme doit tourner et afficher la bonne sortie |
| Programmes mis de côté | De vrais programmes Tulpa jamais présents dans les données d’entraînement |
| Agent | Tâches de bout en bout dans la boucle de l’agent avec `tulpa` 3.5.0 |

Les derniers résultats sont sur la [page Tulpa AI](../ai.html#model).

## Apps

- **Android** : une app native avec chat en streaming, l’agent, des projets, un éditeur et des outils.
- **iOS** : une app SwiftUI avec les mêmes écrans (iOS 17+), installée avec AltStore ou SideStore pendant l’aperçu.

Le modèle tourne sur les serveurs de HermiTech ; les poids ne sont pas distribués. Pro est un abonnement mensuel souscrit depuis le chat web via Stripe Checkout. Pour une licence commerciale, contactez [HermiTech Holdings LLC](https://hermi-tech-web.vercel.app/pages/contact/).
