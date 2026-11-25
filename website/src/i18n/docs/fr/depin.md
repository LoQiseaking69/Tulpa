# DePIN : identité des appareils et contributions vérifiables

`depin::` et `std/depin` donnent à un appareil Tulpa une identité cryptographique et lui permettent de prouver le travail qu’il apporte à un réseau d’infrastructure physique décentralisé (DePIN) : calcul, stockage, bande passante, captation, tâches robotiques. Un vérificateur admet les appareils, contrôle leurs reçus signés et clôt chaque époque en une racine de Merkle et des totaux par appareil. Cette racine et ces totaux sont tout ce dont un programme de règlement a besoin, quelle que soit la chaîne qui paie.

Le module est indépendant de toute chaîne et ne dépend pas du réseau. Il n’ajoute aucun crate : il utilise le crate `ring` que Tulpa embarque déjà pour la sécurité de Link.

⟦CODE 0⟧

Le programme exécutable complet est [`examples/depin`](../examples/depin/main.rav) : trois appareils sur un réseau Tulpa Link simulé, un nœud vérificateur, des rejeux refusés, des plafonds, du travail en double et une tentative sybil, puis le règlement et une preuve de Merkle.

## Identité

| Appel | Résultat |
|---|---|
| `depin::identity(path=nil, create=false)` | la clé de l’appareil sur disque. Par défaut `$TULPA_DEPIN_HOME/device.key`, sinon `~/.tulpa/depin/device.key`. Créée avec le mode 0600 ; refusée si le groupe ou les autres peuvent la lire. |
| `depin::ephemeral(seed_hex=nil)` | une clé en mémoire. Avec une graine de 64 chiffres hexadécimaux, elle est déterministe (simulation et tests). |

Un `DeviceIdentity` possède `pubkey()` (alias `address()`), `public_hex()`, `fingerprint()`, `source()` et `sign(kind, payload)`.

Les clés sont en **Ed25519** : `pubkey()` est donc en base58 et c’est aussi une adresse Solana valide. La clé de l’appareil est distincte de la clé Tulpa Link (X25519, utilisée pour les sessions Noise). `Device.bind_link(hex)` signe une déclaration `link-binding` qui relie les deux.

## Enveloppes

`id.sign(kind, payload)` renvoie :

⟦CODE 1⟧

La signature couvre exactement ces octets :

⟦CODE 2⟧

Le JSON canonique a des clés d’objet triées, aucun espace, et des entiers écrits comme des entiers. Comme le type (kind) fait partie des octets signés, une attestation ne peut pas être rejouée comme reçu. `depin::message(kind, payload)` renvoie la chaîne exacte, pour que d’autres signataires puissent la reproduire :

- **Un portefeuille** (Phantom, Solflare, un Ledger) la signe avec `signMessage`. C’est ainsi qu’est produit l’aval du propriétaire, sur ordinateur ou sur mobile.
- **Le programme Ed25519 de Solana** la vérifie, si bien qu’un programme on-chain peut contrôler la signature d’un appareil par introspection d’instructions.

| Appel | Résultat |
|---|---|
| `depin::verify(env, signer=nil, kind=nil)` | `true` si la signature est valide et si le signataire et le type correspondent quand ils sont fournis |
| `depin::open(env)` | `{kind, payload, signer}`. Lève une erreur si l’enveloppe est invalide. |
| `depin::canonical(value)` | JSON canonique |
| `depin::sha256(data)` / `depin::leaf(data)` | condensé hexadécimal / hachage de feuille de Merkle |
| `depin::base58_encode(hex_or_bytes)` / `depin::base58_decode(s)` | base58 ⇄ hexadécimal |

**Utilisez des entiers pour tout ce qui est additionné ou payé.** Les flottants se sérialisent de façon déterministe dans Tulpa, mais d’autres langages peuvent les afficher autrement, ce qui casse les signatures. Exprimez les quantités dans une unité de base : `gpu_ms`, `byte_hours`, `tasks`.

## Admission (anti-sybil)

Faire admettre un appareil demande trois étapes. Chacune comble une faille :

1. `led.challenge(device)` émet un nonce neuf de 16 octets, utilisable une seule fois.
2. L’**appareil** signe une `attestation` : `{network, device, owner, nonce, claims}`. `claims` contient des informations matérielles et logicielles (modèle, hachage du firmware et, plus tard, une attestation TPM ou d’élément sécurisé).
3. Le **portefeuille du propriétaire** signe un `endorsement` : `{network, device, owner, nonce}`.

`led.admit(attestation, endorsement)` refuse un appareil quand :

- l’une des signatures est invalide
- les enveloppes concernent un autre réseau
- le propriétaire et l’appareil ont la même clé
- le nonce est périmé ou n’a pas été émis
- l’appareil est déjà enregistré
- le propriétaire a déjà `max_devices_per_owner` appareils actifs

Sans la signature du propriétaire, n’importe qui pourrait inonder le réseau de clés. Avec elle, la résistance aux attaques sybil repose sur le coût des portefeuilles, plus le plafond par propriétaire. Des plafonds pondérés par le stake arriveront avec le programme on-chain (voir [le plan de l’écosystème](ecosystem_plan.md)).

## Reçus

`dev.receipt(epoch, resource, amount, work_id, evidence=nil)` signe :

⟦CODE 3⟧

`led.accept(env)` renvoie `{ok: true, leaf}` ou `{ok: false, reason}`. Le motif commence par une catégorie : `signature`, `kind`, `network`, `signer`, `malformed`, `unregistered`, `revoked`, `replay`, `epoch`, `resource`, `cap` ou `duplicate`. `led.summary().rejected` compte les refus par catégorie.

| Règle | Pourquoi |
|---|---|
| `seq` strictement supérieur au dernier `seq` accepté de l’appareil | Empêche le rejeu. `Device` utilise par défaut l’horloge murale en millisecondes (`clock: true`), si bien que la séquence survit aux redémarrages. Une horloge qui recule échoue en sécurité : le reçu est refusé, jamais compté deux fois. |
| `epoch` ≤ l’époque courante et ≥ courante − `grace_epochs`, non close, et pas antérieure à l’admission | Les déclarations tardives ou antidatées sont refusées. |
| `amount` ≤ le plafond de la ressource par appareil et par époque | Borne ce qu’une clé peut déclarer. Les surdéclarations sont refusées et consignées dans `led.flags()`. |
| `work_id` unique par époque | Un même travail ne peut pas être payé deux fois. Un second appareil qui revendique le travail d’un autre est signalé `duplicate_work`. |
| appareil non révoqué | `led.revoke(device, reason)` prend effet immédiatement. |

`evidence` est un hachage facultatif de la sortie du travail. Il permet à un auditeur ou à un protocole de contestation de réexécuter et de comparer. Les reçus résument le travail. Les flux de télémétrie et le trafic de contrôle restent sur des topics Link ordinaires et ne passent jamais par le registre.

## Époques et règlement

| Appel | Résultat |
|---|---|
| `led.advance(epoch)` | démarre une époque ultérieure. Les reçus dans la limite de `grace_epochs` restent acceptés. |
| `led.close(epoch)` | `{epoch, root, count, totals}`. Gèle l’époque et passe au-delà. |
| `led.closed(epoch)` | ce même résultat, ou `nil` |
| `led.proof(epoch, i)` | `{leaf, root, proof: [{hash, left}]}` pour le reçu `i` |
| `depin.merkle_verify(leaf, proof, root)` | vérifie une preuve |
| `depin::merkle_root(leaves)` / `depin::merkle_proof(leaves, i)` | l’arbre sur vos propres feuilles |

L’arbre hache les feuilles en `SHA-256(0x00 ‖ signed message)` et les nœuds en `SHA-256(0x01 ‖ left ‖ right)`. Un nœud impair est promu tel quel, jamais dupliqué : deux listes de reçus différentes ne peuvent donc pas partager une racine. Une époque vide a la racine entièrement nulle.

## Récompenses

`depin.score(totals, weights)` transforme `{device: {resource: amount}}` en un poids entier par appareil : la somme de `amount × weight[resource]`.

`depin::rewards(weights, pool)` répartit un `pool` entier d’unités de base (par exemple les unités de base d’un jeton selon les décimales de son mint) au prorata de ces poids. Il arrondit selon la méthode du plus fort reste, départage les égalités par ordre de clé, et calcule sur 128 bits. Les parts totalisent toujours exactement `pool`, et les mêmes entrées donnent toujours la même répartition. Un backend, un auditeur et un programme on-chain peuvent ainsi s’accorder à l’unité près.

Le calendrier d’émission (la taille de `pool` à chaque époque) relève de la tokenomique. Il n’est pas codé ici.

## Persistance

`led.export()` renvoie l’état complet en JSON canonique : appareils, numéros de séquence, reçus en attente, époques closes avec leurs feuilles, signalements et décomptes de refus.

`depin.load(state)` reconstruit un registre à partir de cet export et revérifie tout :

- chaque reçu en attente repasse par le processus normal d’acceptation, signature comprise
- la racine de chaque époque close est recalculée à partir de ses feuilles

Un export altéré est refusé.

## Via Tulpa Link

`depin.serve_verifier(node, ledger)` expose ces services sur un nœud Link :

- `/depin/<network>/challenge`
- `/depin/<network>/admit`
- `/depin/<network>/receipt`
- `/depin/<network>/summary`

Côté appareil, `dev.join(node, endorse_fn)` et `dev.submit(node, receipt)` les appellent. En UDP, ces appels voyagent dans les sessions Noise_XX de Link. Les reçus sont de toute façon signés par eux-mêmes : ils se vérifient donc de la même manière, quel que soit le transport (Link, HTTP ou un fichier).

## Client de l’API HTTP

`depin.Api(url: ...)` dialogue avec la `depin-api` de HermiTech, ou avec tout serveur qui implémente la même `/v1`. Il utilise `curl` via `proc::`, la politique des processus s’applique donc.

| Méthode | Rôle |
|---|---|
| `challenge(device)` | obtient un nonce à usage unique pour l’attestation |
| `admit(attestation, endorsement)` | demande au serveur d’admettre l’appareil |
| `submit(receipt)` / `submit_batch(list)` | envoie des reçus ; renvoie `{ok, leaf}` ou `{ok: false, reason}` |
| `claims(wallet)` | lit les paiements réclamables d’un portefeuille |
| `health()` / `network()` | état du serveur |
| `next_workload(id)`, `report_status(id, status)`, `commands(id, after)` | requêtes signées avec la clé de l’appareil (en-têtes `x-tulpa-*` sur le hachage du corps) |

## Ce que ce module n’est pas

- Il ne déplace pas de jetons et ne soumet pas de transactions. Le règlement est un composant distinct qui lit les époques closes.
- Il ne prouve pas que le travail a physiquement eu lieu. Il prouve **qui** déclare **quoi**, et il impose des limites aux déclarations. La confiance accordée à une déclaration dépend des preuves, des audits par sondage et de l’attestation matérielle dans `claims`. L’attestation par élément sécurisé est la prochaine étape prévue.
- Les montants de récompense calculés ici sont de l’arithmétique sur des déclarations. Ce ne sont pas des projections financières.

## Règlement (indépendant de la chaîne)

Une époque close est réglée en deux étapes.

1. **Paiements.** `depin.payouts(ledger, batch, weights, pool)` répartit `pool` entre les appareils selon leur score. Il additionne ensuite la part de chaque portefeuille propriétaire et construit l’**arbre des paiements**, avec une feuille par bénéficiaire.
2. **Soumission.** Un adaptateur soumet l’arbre. `depin.settle(adapter, ledger, batch, weights, pool)` réalise les deux étapes.

Une feuille de paiement est un binaire à largeur fixe : n’importe quelle chaîne peut donc la reconstruire sans JSON :

⟦CODE 4⟧

L’arbre suit la même règle de nœuds que les reçus. `depin::payout_leaf(epoch, recipient, amount)` et `depin::payout_tree(epoch, {recipient: amount})` renvoient `{epoch, root, total, count, claims}`, et chaque réclamation porte sa propre `proof`.

| Adaptateur | Rôle |
|---|---|
| `depin.NullSettlement()` | garde les soumissions en mémoire (simulation, tests) |
| `depin.FileSettlement(dir: "...")` | écrit `epoch-N.json` (`tulpa-depin-settlement/1`) pour un régleur externe |
| votre propre `struct X impl Settlement` | `name()` et `submit(batch, tree)`, pour une autre chaîne ou une base de données |

Le service de règlement TLP de HermiTech lit ces lots et publie la racine dans le programme de récompenses Solana. Les bénéficiaires y réclament avec leur preuve. Rien dans Tulpa ne dépend de TLP ni de Solana. Un réseau peut régler sur n’importe quelle chaîne, ou sur aucune.

**Portefeuilles externes.** Les portefeuilles de navigateur, de téléphone et matériels signent eux-mêmes `depin.message(kind, payload)`. `depin.external_envelope(kind, payload, pubkey, sig)` enveloppe le résultat et le vérifie.

## Calendrier d’émission

`depin.emission(epoch, allocation, era_epochs = 104)` donne les unités de base libérées lors d’une époque. L’allocation est libérée par ères de division par deux : l’ère *k* libère `allocation / 2^(k+1)`, répartie à parts égales sur ses `era_epochs` époques. Le total ne peut jamais dépasser `allocation`. Le programme de récompenses Solana utilise la même formule comme plafond on-chain. Avec l’allocation contributeurs proposée pour TLP, de 500 000 000 jetons (9 décimales), et des époques hebdomadaires, l’époque 0 libère 2 403 846,15 TLP, et le rythme est divisé par deux toutes les 104 semaines.

## Ligne de commande

⟦CODE 5⟧
