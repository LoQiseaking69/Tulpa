# Rédiger la documentation

Ce site se trouve dans le dossier [`website/`](https://github.com/LoQiseaking69/Tulpa/tree/main/website) du dépôt Tulpa et est généré à partir de Markdown. Ajouter une page prend deux étapes et ne demande aucun outil de build autre que Node.js.

## Ajouter une page

1. Créez `website/src/docs/my-page.md`. Le premier `# Heading` devient le titre de la page.
2. Enregistrez-la dans `website/src/docs/_nav.json`, dans la bonne section :

⟦CODE 0⟧

3. Prévisualisez en local :

⟦CODE 1⟧

Un push sur `main` reconstruit et déploie le site via GitHub Actions.

## Fonctionnalités Markdown

| Fonctionnalité | Comment |
|---|---|
| Coloration Tulpa | Encadrez le code avec ` ```tulpa ` (ou `rav`). `bash`, `json`, `python`, `rust`, `toml`, `yaml`, `xml`, `lua` et `powershell` sont aussi colorés. |
| Sortie de programme | Encadrez avec ` ```text `. |
| Encadrés | Une citation commençant par `> [!NOTE]`, `> [!TIP]`, `> [!WARNING]` ou `> [!IMPORTANT]`. |
| Liens entre pages | Liez le fichier Markdown : `[CLI](cli.md)` ou `[units](language-guide.md#units-of-measure)`. Ils sont réécrits en `.html` au build. |
| Images | Placez-les dans `src/assets/img/` et liez `../assets/img/...`. |
| Table des matières | Générée automatiquement à partir des titres `##` et `###`. |

> [!TIP]
> Chaque page a un lien **Edit this page** qui ouvre le fichier source sur GitHub.

## Pages lues depuis le dépôt

Les pages du guide du langage, des bibliothèques, de l’intégration des appareils et de la configuration de l’éditeur sont rendues directement depuis `docs/language_guide.md`, `docs/libraries.md`, `docs/device_integration.md` et `editors/README.md`, et la galerie d’exemples depuis `examples/`. Chacun n’existe qu’en un exemplaire : modifiez le fichier sur place et le site le reprend au build suivant. Ces pages sont enregistrées dans `_nav.json` avec `"repo"` au lieu de `"file"` :

⟦CODE 2⟧

## Extraits des pages d’accueil

Le code des pages d’accueil vient de `website/src/snippets/`, chacun avec sa vraie sortie dans un fichier `.out.txt`. Après avoir modifié le langage, reconstruisez puis rafraîchissez-les :

⟦CODE 3⟧

## Style

- Commencez par ce que le lecteur peut faire, puis donnez les détails.
- Gardez les exemples de code exécutables, et montrez la vraie sortie dans un bloc `text`.
- Utilisez des unités dans les exemples (`0.5[m/s]`, pas `0.5`). C’est tout l’intérêt du langage.

## Traductions

Les textes traduits des pages sont dans `website/src/i18n/<lang>.json`, et les documents traduits dans `website/src/i18n/docs/<lang>/<slug>.md`. Dans une traduction, chaque bloc de code s’écrit sous forme de marqueur `⟦CODE n⟧`, recopié depuis la source anglaise au build, et les titres doivent garder le même ordre et le même nombre qu’en anglais. Vérifiez la couverture avec `python3 scripts/i18n.py` et `python3 scripts/docs_i18n.py check`.
