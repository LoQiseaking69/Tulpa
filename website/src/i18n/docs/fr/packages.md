# Paquets et registre communautaire

`tulpa pkg` gère les dépendances d’un projet. `tulpa registry` fait tourner le registre communautaire sur lequel publient les développeurs tiers. Un paquet est publié une fois, et la même archive s’installe ensuite partout où tourne `tulpa` : ordinateur, CI, projets .RAV IDE et Tulpa Field.

⟦CODE 0⟧

## Manifeste : `tulpa.json`

⟦CODE 1⟧

| Champ | Valeurs |
|---|---|
| `name` | Lettres minuscules, chiffres, `-` et `_`, commençant par une lettre. S’importe avec `import "servo-tools"`, qui le lie sous le nom `servo_tools`. |
| `kind` | `library`, `robotics`, `sim-backend`, `language-extension`, `ide-plugin`, `std-extension`, `runtime-integration` ou `tool` |
| `capabilities` | API privilégiées utilisées par le paquet : `proc`, `net`, `fs`, `sim`, `hw`, `native`. Le registre les vérifie (voir [Sécurité](#security)). |
| `tulpa` | Les versions de Tulpa prises en charge. Vérifié à l’installation. |
| `platforms` | `desktop`, `android`, `ios`, `firmware` |
| `channel` | `stable` (par défaut), `beta` ou `dev`. C’est le type de version le plus récent que le projet acceptera. |

Les **versions** suivent semver 2.0. L’étiquette de préversion fixe le canal : `-alpha`, `-dev` et `-nightly` sont dev ; toute autre préversion, comme `-beta` ou `-rc`, est beta.

Les **contraintes** peuvent prendre ces formes : `^1.2` (compatible ; un simple `1.2` signifie la même chose), `~1.2.3` (correctifs uniquement), `>=1.0, <2.0`, `=1.2.3`, `1.x`, `*` et `a || b`.

## Commandes

| Commande | |
|---|---|
| `init`, `add <name>[@req]`, `remove <name>` | Modifie les dépendances (`add` fixe `^plus récente`) |
| `install [--locked] [--offline] [--deny proc,net]` | Installe exactement ce que dit `tulpa.lock`. Sans fichier de verrouillage, résout d’abord. `--locked` échoue si le fichier de verrouillage est périmé. |
| `update [name] [--channel beta]` | Résout à nouveau vers les versions autorisées les plus récentes. L’ancien fichier de verrouillage est conservé sous `tulpa.lock.prev`. |
| `rollback` | Restaure le fichier de verrouillage précédent et réinstalle depuis le cache |
| `list`, `tree` | Ce qui est installé |
| `verify` | Vérifie les fichiers installés face aux hachages enregistrés à l’installation |
| `audit` | Avis, capacités et résultats d’analyse de chaque paquet installé |
| `search <q> [--kind K]`, `info <name>`, `docs <name> [version]` | Découverte. `--json` produit une sortie lisible par les IDE. |
| `scan [dir]` | Lance en local l’analyse de sécurité du registre |
| `publish [--dry-run]` | Signe et téléverse le paquet courant |
| `yank <name> <v> [--undo]`, `owner add\|remove <name> <key>` | Maintenance |
| `review <name> <1-5> [text]`, `issue <name> <title> <body> [--kind ...]`, `comment <name> <id> <text>`, `profile --display_name=…` | Communauté |
| `key` | Votre clé d’éditeur. Elle est créée à la première utilisation (`~/.tulpa/publisher.key`, mode 0600, ou `$TULPA_PUBLISHER_KEY`). |
| `cache dir\|clean` | Le cache d’archives adressé par contenu (`~/.tulpa/cache`, ou `$TULPA_CACHE`) |

**Choix du registre.** Le registre utilisé est le premier défini parmi : `--registry`, le `registry` du manifeste, `$TULPA_REGISTRY`, puis le registre public à `https://tulpa-website.vercel.app/registry`. Une URL de registre est `https://…`, `http://…` (développement local) ou `file:///path`.

## Fonctionnement des installations

1. **Résolution.** Une recherche avec retour arrière choisit la version la plus récente de chaque paquet qui satisfait toutes les contraintes. Sont exclues à ce stade les versions d’un canal plus récent que celui du projet, celles qui exigent un autre Tulpa et les versions retirées. Tant qu’elles conviennent encore, les versions déjà présentes dans `tulpa.lock` sont conservées : ajouter une dépendance ne met donc pas les autres à niveau. Un conflit est signalé avec toutes les contraintes en cause (`left 1.0.0 needs motor ^1.0`, `right 1.0.0 needs motor ^2.0`).
2. **Verrouillage.** `tulpa.lock` enregistre la version exacte, le registre, le SHA-256, la clé de l’éditeur, la signature de la version et les capacités de chaque paquet. Committez-le : `tulpa pkg install --locked` sur une autre machine reproduit le même arbre, octet pour octet.
3. **Téléchargement et vérification.**
   - Les archives vont dans le cache, indexées par leur SHA-256.
   - Une archive dont le hachage diffère du fichier de verrouillage est refusée.
   - De même pour une archive dont la signature d’éditeur ne se vérifie pas.
   - Et pour une archive qui se décompresse sous un autre nom ou une autre version, ou qui contient des chemins dangereux (chemins absolus, `..`, liens symboliques).
4. **Installation.**
   - Les paquets sont extraits dans `tulpa_modules/<name>/`, écrits d’abord dans un dossier temporaire puis renommés en place.
   - Chaque installation enregistre un hachage par fichier, ce que vérifie `tulpa pkg verify`.
   - Les paquets qui ne figurent plus dans le fichier de verrouillage sont supprimés.
5. **Import.** `import "name"` cherche dans `tulpa_modules/` du dossier le plus proche contenant un `tulpa.json`, après la bibliothèque standard.

Les versions retirées restent installables depuis un fichier de verrouillage existant (pour que les builds continuent de fonctionner), mais les nouvelles résolutions les ignorent.

## Sécurité

- **Identité de l’éditeur.**
  - Chaque version est signée en Ed25519 sur `tulpa-pkg/1 <name> <version> <sha256>`.
  - La première clé qui publie un nom en devient propriétaire. Les propriétaires peuvent ajouter ou retirer des copropriétaires.
  - Le registre n’accepte une version que d’un propriétaire, et les versions sont immuables.
  - Les administrateurs du registre peuvent marquer un éditeur comme vérifié (`verify-publisher`).
- **Requêtes signées.**
  - Chaque écriture (publication, retrait, propriétaires, avis, tickets, profils, alertes) est un objet JSON signé par la clé de l’expéditeur. Il n’y a ni comptes ni mots de passe.
  - Les requêtes de plus de 5 minutes, rejouées ou altérées sont refusées.
- **Analyse de sécurité.** Le registre l’exécute à chaque publication, et `tulpa pkg scan` l’exécute en local.
  - Toute API privilégiée utilisée par les sources doit être déclarée dans `capabilities`. Un usage non déclaré est une erreur et le téléversement est refusé.
  - Sont signalés comme avertissements : commandes shell, code généré, gros blocs encodés et binaires natifs (qui nécessitent aussi la capacité `native`).
- **Consentement aux capacités.** Les installations listent les capacités de chaque paquet, et `--deny proc,net` refuse les paquets qui en ont besoin.
- **Alertes.**
  - Les administrateurs du registre publient des alertes (`tulpa pkg advisory <name> <affected> <severity> <summary> [--malicious]`). `install` et `audit` les vérifient.
  - Un paquet signalé comme malveillant n’est pas installé du tout.
  - N’importe qui peut signaler un paquet avec `tulpa pkg issue <name> ... --kind security` ou `--kind malicious`.
- **Transport.** Les registres `https://` utilisent TLS 1.3 (rustls). Même en HTTP en clair ou via un miroir compromis, l’intégrité est assurée par les hachages du fichier de verrouillage et les signatures des éditeurs.

L’analyse lit le texte source, et dans Tulpa toute opération privilégiée est un module nommé : l’analyse les voit donc toutes. C’est une barrière et une déclaration, pas un bac à sable. Exécutez le code auquel vous ne faites pas confiance sous votre propre politique de processus (`TULPA_PROC=deny`) et vos propres politiques réseau.

## Faire tourner un registre

⟦CODE 2⟧

En plus de la structure statique, le serveur répond à ces requêtes :

| Requête | Renvoie ou fait |
|---|---|
| `GET /api/search?q=&kind=&category=&tag=` | Résultats de recherche |
| `GET /api/package/<name>` | Métadonnées, versions, profils des propriétaires, note, avis, tickets, alertes |
| `GET /api/docs/<name>/<version>` | README, journal des modifications, guide de contribution, exemples, et une référence d’API générée à partir des commentaires `#` placés au-dessus des déclarations `fn`, `struct` et `const` de premier niveau |
| `POST /api/publish`, `/api/yank`, `/api/owners`, `/api/review`, `/api/issue`, `/api/comment`, `/api/profile`, `/api/advisory`, `/api/verify-publisher` | Les écritures signées décrites dans [Sécurité](#security) |

Il refuse d’écouter au-delà de la boucle locale sans TLS.

**Hébergement statique.** Un dossier de registre fonctionne aussi comme site statique, et c’est ainsi que tourne le registre public : le dossier `registry/` du dépôt est publié avec le site web. Les registres statiques servent les installations, la recherche (`search.json`) et les alertes. Y publier revient à lancer `tulpa pkg publish --registry file://…` puis à committer le résultat.

## Distribution dans tout l’écosystème

- **La même archive partout.** Les archives `.tpkg` contiennent des sources Tulpa et des métadonnées, et elles sont canoniques : les mêmes sources donnent toujours les mêmes octets et le même hachage. La même archive s’installe donc sur tous les systèmes de bureau, en CI, dans les projets .RAV IDE et dans Tulpa Field.
- **Intégration aux IDE.** Les IDE appellent `tulpa pkg search|info|install|list --json`.
- **Firmware.** Les paquets qui déclarent `firmware` dans `platforms` sont intégrés au firmware par `tulpa bundle` / `tulpa deploy` comme tout autre import.
- **Code natif.** Les paquets qui ont besoin de code natif déclarent `native` et sont signalés à la publication. Voir les builds par plateforme ci-dessous.

### Builds natifs par plateforme

Un paquet transporte ses builds natifs dans `native/<os>-<arch>/`, un dossier par cible (os `linux`, `macos`, `windows`, `android`, `ios` ; arch `x86_64`, `aarch64`, `armv7`, `x86`, `riscv64`) :

⟦CODE 3⟧

- **Une seule version signée.** Toutes les cibles sont livrées dans la même archive : la signature de l’éditeur et le hachage du fichier de verrouillage couvrent donc chaque build. L’index liste les `targets` de la version.
- **L’installation n’en garde qu’un.** `tulpa pkg install` n’extrait que `native/<cette machine>/` (marqué exécutable). `--platform <os>-<arch>` ou `TULPA_PKG_PLATFORM` installe pour une autre machine, comme un Raspberry Pi ou un appareil Android. Un paquet qui a des builds natifs mais aucun pour la plateforme est refusé, et l’erreur liste les cibles disponibles.
- **Trouver le build.** `proc::native(package, program)` renvoie le chemin du build installé pour cette machine (`.exe` ajouté sous Windows). `proc::platform().target` est le `<os>-<arch>` de cette machine.
- **Vérifications.** Les builds natifs nécessitent la capacité `native`, que `--deny native` refuse à l’installation. Les noms de dossiers doivent être des cibles valides.
- **Les produire.** Compilez chaque cible sur son propre runner (une matrice de CI Linux, macOS et Windows, ou des compilateurs croisés), rassemblez les sorties dans `native/<target>/`, puis lancez `tulpa pkg publish` une seule fois.
