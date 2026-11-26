# Tulpa Link : le middleware robotique

Tulpa Link relie les éléments d’un système robotique : robots, capteurs, contrôleurs et outils, sur une même machine ou à travers un réseau. Il est conçu pour Tulpa et n’est pas une copie de ROS 2 ni de DDS :

- **Les unités font partie du type.** Un topic déclaré en `[m/s]` n’accepte que des vitesses. Un abonné qui déclare `[m]` pour le même topic est signalé comme incompatible lorsque les nœuds se découvrent. Les valeurs voyagent en SI : un abonné `[cm]` et un éditeur `[m]` interopèrent donc exactement.
- **Le même programme tourne sur un réseau simulé.** Le transport par défaut est un réseau interne au processus, sur l’horloge virtuelle, avec latence, gigue, pertes et partitions déterminées par une graine : un test distribué est donc reproductible.
- **Pas de broker, pas d’IDL, pas de génération de code.** Les nœuds se découvrent entre eux ; un schéma est une valeur Tulpa.
- **Les données distantes fonctionnent avec les constructions de sûreté du langage.** Chaque topic expose un signal : les règles `when` et les enveloppes `always` peuvent donc surveiller des données venant d’une autre machine.

⟦CODE 0⟧

## Nœuds et transports

`link.node(name, domain: 0, transport: nil, peers: [], security: nil, trust: nil, cipher: nil, identity: nil)`

| Transport | Usage |
|---|---|
| `"sim"` (par défaut) | Tous les nœuds du programme partagent un réseau déterministe. Façonnez-le avec `link.network(latency: 2[ms], jitter: 1[ms], loss: 0.1, seed: 7)` et coupez des liens avec `link.partition(a, b)`. |
| `"udp"` | De vraies sockets. Les nœuds d’un même hôte et d’un même réseau local se trouvent seuls. Passez `peers: ["10.0.0.7"]` pour les hôtes que la diffusion n’atteint pas. |

Définissez `TULPA_LINK=udp` pour basculer tout un programme sans le modifier. Les nœuds ne voient que ceux du même `domain` (de 0 à 200 en UDP).

Un nœud travaille quand il tourne : `node.spin()`, `link.spin_all()` ou `link.spin_for(duration, period)`. Appelez l’un d’eux depuis votre boucle de contrôle.

## Topics

⟦CODE 1⟧

**Schémas**

| Schéma | Accepte |
|---|---|
| `"any"` | tout ce qui peut être envoyé ; compatible avec tous les schémas |
| `"int"`, `"float"`, `"bool"`, `"str"` | ce type |
| `"[m/s]"` | une grandeur de cette dimension ; les valeurs reçues s’affichent dans l’unité déclarée |
| `["[m]"]` | une liste de ce schéma |
| `{x: "[m]", ok: "bool"}` | un enregistrement avec exactement ces champs |

Une valeur qui ne correspond pas est une erreur à `publish`, par exemple `/rover/speed: expected a quantity in [m/s], got a quantity in [m]`.

**Qualité de service**

| Option | Effet |
|---|---|
| au mieux (par défaut) | Les messages en retard et les doublons sont abandonnés ; rien n’est renvoyé. Pour les flux de capteurs. |
| `reliable: true` (des deux côtés) | Chaque message arrive, dans l’ordre. L’éditeur conserve `keep` messages pour les renvoyer. |
| `latched: true` | Un abonné qui arrive tard reçoit la dernière valeur. Pour les cartes et la configuration. |
| `deadline: 100[ms]` | Un événement `deadline` se déclenche si aucun message n’arrive pendant cette durée. |

## Services et paramètres

⟦CODE 2⟧

Les requêtes sont renvoyées jusqu’à obtenir une réponse, et un serveur exécute chaque requête une seule fois. Une erreur levée par le gestionnaire est levée chez l’appelant. `call` lève une erreur si personne ne sert ce nom ou si le délai expire.

`serve_with_caller(name, f)` transmet aussi l’appelant : `f(request, {peer, node, key})`. Sur un nœud sécurisé, `key` est la clé publique de l’appelant (hex), telle qu’authentifiée par la poignée de main Noise : un service peut donc autoriser par clé. Sur un nœud non sécurisé, elle vaut `nil`. L’exécution distante de processus (`serve_exec` de `std/proc`) repose là-dessus.

⟦CODE 3⟧

⟦CODE 4⟧

## Événements et graphe

`node.on_event(f)` reçoit des dictionnaires `{kind, ...}` : `peer_joined`, `peer_lost` (après 1,5 s de silence, ou immédiatement quand le pair se ferme), `deadline` et `incompatible` (avec la raison). `node.peers()` liste les nœuds actuellement visibles. `node.graph()` renvoie chaque nœud avec les topics qu’il publie et auxquels il est abonné, et les services qu’il propose.

Depuis un terminal, sur un réseau UDP :

⟦CODE 5⟧

.RAV IDE affiche le même graphe dans son panneau Network.

## Format de transmission

Un datagramme UDP par paquet, little-endian :

⟦CODE 6⟧

| Type | Corps |
|---|---|
| 1 announce | nom, puis pour chaque point de terminaison : rôle (0 pub, 1 sub, 2 service), topic, hachage du schéma u32, drapeaux (1 fiable, 2 persistant), dernière séquence u64 |
| 2 data | topic, séquence u64, horodatage f64, valeur |
| 3 nack | topic, nombre u16, séquences |
| 4 request | service, id de requête u64, valeur |
| 5 reply | id de requête u64, ok u8, valeur |
| 6 bye | rien |

Les chaînes sont une longueur u16 suivie d’UTF-8. Les valeurs sont étiquetées : 0 nil, 1 false, 2 true, 3 int (i64), 4 float (f64), 5 chaîne (longueur u32), 6 liste (nombre u32), 7 dictionnaire (nombre u32, paires clé/valeur), 8 grandeur (f64 en SI, puis huit exposants de dimension i8 : m, kg, s, A, K, mol, cd, rad).

Les nœuds s’annoncent toutes les 250 ms. En UDP, un nœud se lie au premier port libre de `7400 + 16 × domain ... + 15` et s’annonce sur ces ports en localhost, sur l’adresse de diffusion et sur chaque adresse de `peers`. Les données sont envoyées directement aux abonnés correspondants.

## Sécurité

En UDP, les nœuds sont **chiffrés et mutuellement authentifiés par défaut** (version 2 du format). Sur le réseau `sim` interne au processus, la sécurité est désactivée sauf si vous la demandez (`security: "required"`), ce qui vous donne un moyen déterministe de tester du code sécurisé.

⟦CODE 7⟧

| Option | Valeurs |
|---|---|
| `security` | `"required"` (par défaut en UDP) ou `"off"`. Off n’est jamais choisi automatiquement. |
| `trust` | `"keyring"` (par défaut : votre propre clé plus le fichier `trusted`), une liste de clés publiques (uniquement celles-là), ou `"any"` (chiffré, mais toute clé est acceptée : aucune protection contre une attaque de l’homme du milieu) |
| `cipher` | `"chacha20-poly1305"` (par défaut) ou `"aes-256-gcm"`. Les deux pairs doivent utiliser le même. |
| `identity` | chemin d’un fichier de clé (par défaut `~/.tulpa/link/identity.key`, ou `$TULPA_LINK_HOME`) |

### Clés

⟦CODE 8⟧

Depuis les programmes, les mêmes opérations sont `tlink::identity() trust(key, label) untrust(key) revoke(key, reason) trusted() revoked()`. `tlink::recheck(node)` abandonne les sessions actives dont la clé a été révoquée depuis leur ouverture.

- **Stockage des clés.** Le fichier d’identité contient une paire de clés X25519. Il est créé avec le mode 0600 dans un dossier 0700, et Tulpa refuse de le charger si d’autres utilisateurs peuvent le lire. Sa création est atomique : deux nœuds qui démarrent ensemble partagent toujours une même identité.
- **Apps hôtes.** Tulpa Field et les autres intégrations peuvent fournir à Tulpa une clé conservée dans le stockage de la plateforme (Android Keystore, iOS Keychain) avec `tulpa::link_sec::set_host_identity(private_key)` au lieu d’un fichier.
- **Ce qui n’est jamais exposé.** Les clés privées n’apparaissent jamais dans la sortie, les événements, `info()` ni la sortie `Debug`.
- **Même identité, même entité.** Les nœuds démarrés avec la même identité se font confiance sans configuration. Cela couvre une machine, ou les processus d’un même utilisateur.
- **Après la perte d’une clé.** Révoquez la clé perdue sur chaque pair, lancez `rotate` sur l’appareil, puis faites confiance à la nouvelle clé.

### Protocole

1. **Découverte.** Chaque nœud diffuse une petite balise en clair contenant son id de nœud et son nom. Les annonces de topics et de services ne sont jamais diffusées ; elles voyagent scellées, uniquement vers des pairs authentifiés.
2. **Poignée de main.** Le nœud à l’id le plus bas lance `Noise_XX_25519_<cipher>_BLAKE2s` avec l’autre nœud (Noise est le cadre sur lequel repose WireGuard). La poignée de main apporte l’authentification mutuelle des clés statiques, la confidentialité persistante grâce au Diffie-Hellman éphémère et des noms de nœuds transmis chiffrés. Le prologue lie `tulpa-link/2`, le domaine et l’algorithme de chiffrement : un pair qui ne correspond pas fait échouer la poignée de main au lieu de négocier à la baisse.
3. **Vérification de confiance.** La clé statique du pair doit être de confiance et non révoquée. Sinon, la poignée de main est abandonnée et un événement `peer_rejected` indique la clé et la raison.
4. **Transport.** Chaque paquet Link est scellé en AEAD sous les clés de session, avec un compteur explicite de 64 bits. L’en-tête extérieur est répété dans le texte chiffré et comparé après déchiffrement. Une fenêtre glissante de 1024 paquets rejette les rejeux. Les paquets envoyés avant l’existence d’une session sont mis en file (jusqu’à 64) et livrés ensuite. Un pair qui change d’adresse est suivi dès que ses paquets s’authentifient.
5. **Renouvellement des clés.** L’initiateur renégocie toutes les 120 s. Une session ne peut plus émettre après 180 s.

Le protocole est implémenté avec [snow](https://github.com/mcginty/snow) (Noise), dont les primitives sont X25519, ChaCha20-Poly1305 ou AES-256-GCM, et BLAKE2s. Tulpa n’implémente aucun algorithme cryptographique de son cru.

### Modèle de menace

| Attaquant | Résultat |
|---|---|
| Écoute du réseau | Ne voit que les balises : ids de nœuds, noms de nœuds et volume de trafic. Les topics, valeurs, services et paramètres sont chiffrés. |
| Attaquant actif (injection, modification, rejeu, réordonnancement) | Les paquets forgés ou modifiés échouent à l’authentification. La fenêtre refuse les rejeux. Les modifications d’en-tête sont détectées. |
| Homme du milieu présentant sa propre clé | Refusé, sauf si cette clé est de confiance. Avec `trust: "any"`, l’attaque réussit ; c’est ce que signifie « any ». |
| Relais ou pont qui retransmet des datagrammes | Peut abandonner, retarder ou réordonner, mais ni lire ni forger. Les sessions sont de bout en bout entre identités de nœuds. |
| Clé d’appareil volée | Révoquez-la partout. Les sessions enregistrées avant le vol restent confidentielles (confidentialité persistante). |
| Rétrogradation vers le clair ou un chiffrement plus faible | Les paquets v1 en clair sont abandonnés et signalés comme `insecure_peer`. L’algorithme de chiffrement est lié à la poignée de main. |
| Déni de service | Hors périmètre au-delà de l’essentiel : les initiations de poignée de main sont limitées par adresse et les files sont bornées. |

Non protégé : qui parle à qui, et quand (analyse de trafic) ; les noms de nœuds dans les balises ; et tout ce qui se passe sur un nœud compromis.

### Firmware

Le nœud de la VM pour firmware parle le même format v2 que l’hôte : poignées de main Noise_XX_25519_ChaChaPoly_BLAKE2s, paquets scellés, fenêtre anti-rejeu et renouvellement des clés. Une carte et un nœud hôte chiffrent donc de bout en bout, directement en UDP ou via `tulpa link bridge` sur une UART. Il est testé face à l’implémentation hôte.

- **Par défaut.** Les nœuds UDP et UART sont sécurisés par défaut, comme sur l’hôte. Le réseau simulé reste en clair. `security: "off"` (des deux côtés) conserve Link v1 en clair.
- **Primitives.** Intégrées sans modification : [Monocypher](https://monocypher.org) 4.0.2 pour X25519 et ChaCha20-Poly1305 selon la RFC 8439, et l’implémentation de référence de BLAKE2 pour BLAKE2s (`runtime/dyn/crypto.c`, régénéré à partir de commits figés par `vendor-crypto.sh`). Les nœuds firmware n’utilisent que ChaCha20-Poly1305 ; AES-GCM est réservé à l’hôte.
- **Aléa.** Les clés éphémères proviennent de `tulpa_hal_random()` : le système sous Linux, le générateur matériel sur ESP32 (`esp_fill_random`), `pico_rand` sur RP2040/RP2350. Un portage HAL personnalisé qui n’en dispose pas ne peut pas démarrer de nœud sécurisé.
- **Identité.** Une carte n’a pas de fichier de clé : son identité est donc intégrée à l’image :

  ```sh
  TULPA_LINK_HOME=keys/rover tulpa link id                # create the board's key once
  tulpa build rover.rav --target rp2040 --dynamic --link-identity keys/rover/identity.key
  tulpa link trust <the key it printed> rover             # on the computers it talks to
  ```

  `TULPA_LINK_IDENTITY=<file>` fait de même pour les builds pilotés par CMake (le modèle de projet ESP-IDF). La clé ne va que dans le fichier objet, pas dans le `.ll` laissé à côté. Pour les builds Linux sans clé intégrée, le nœud utilise le fichier de clé comme sur l’hôte.
- **Confiance.** `trust: [keys]` et `trust: "any"` fonctionnent comme sur l’hôte. Sous Linux, les fichiers du trousseau (`trusted`, `revoked`) s’appliquent aussi. Sur un microcontrôleur, listez les clés qu’il doit accepter.

Les programmes UDP écrits avant la sécurité de Link chiffrent par défaut. Les nœuds qui partagent une identité (le même utilisateur sur une machine) continuent de fonctionner sans changement. Les nœuds sur d’autres machines ont besoin d’un `tulpa link trust` une fois, ou de `security: "off"`.

### TLS 1.3 pour les canaux TCP

La co-simulation passe par TCP, et les connexions distantes utilisent TLS 1.3 :

⟦CODE 9⟧

- **TLS 1.3 uniquement.** L’implémentation est rustls avec le fournisseur ring. Un serveur qui propose TLS 1.2 fait échouer la poignée de main.
- **Identité du serveur.** Le certificat du serveur est vérifié face à votre paquet `ca`, ou face aux racines de Mozilla si aucun `ca` n’est fourni.
- **TLS mutuel.** `cert` et `key` présentent un certificat client.
- **Les valeurs par défaut** viennent de `TULPA_TLS_CA`, `TULPA_TLS_CERT` et `TULPA_TLS_KEY`.
- **Texte en clair.** `cosim::connect` refuse le clair vers toute destination autre que la boucle locale, sauf si `TULPA_COSIM_INSECURE=1` est défini.
- **Le serveur de .RAV IDE.** `python -m tulpa_bridge serve --model m.xml --host 0.0.0.0 --tls-cert srv.pem --tls-key srv.key [--client-ca clients.pem]` héberge un co-simulateur pour des programmes distants (depuis Python : `CoSimServer(..., tls=tls_context(cert, key, client_ca))`). Il ne sert que TLS 1.3 et refuse d’écouter au-delà de la boucle locale sans TLS.

## Sur un microcontrôleur

`import "std/link"` fonctionne en firmware. Un programme qui l’utilise tourne sur la [VM Tulpa pour firmware](embedded.md#the-whole-language-on-a-microcontroller), qui contient une implémentation C du nœud : même format de transmission, chiffrement (voir [Firmware](#firmware)), découverte, schémas, livraison fiable et persistante, services et paramètres. Elle est testée face à l’implémentation hôte dans les deux sens (un nœud firmware et un nœud hôte échangeant un topic fiable et un appel de service, chiffrés et en clair).

| Carte | Transport | Comment elle rejoint la flotte |
|---|---|---|
| Famille ESP32 | `"udp"` (par défaut) | Wi-Fi. Réglez le réseau dans `idf.py menuconfig` → Tulpa (`TULPA_WIFI_SSID`, `TULPA_WIFI_PASSWORD`) ; le modèle de projet s’y connecte avant le démarrage du programme |
| Raspberry Pi et autres cartes Linux | `"udp"` (par défaut) | le réseau de la carte |
| RP2040 et autres cartes sans pile réseau | `"uart"` | un câble série vers un ordinateur qui exécute `tulpa link bridge` |
| la carte simulée (`--target sim`) | `"sim"` (par défaut) | le réseau interne au processus, avec `link.network(latency:, loss:, seed:)` |

⟦CODE 10⟧

⟦CODE 11⟧

Le pont ne fait que retransmettre des datagrammes : la session s’établit donc entre la carte et le nœud de l’ordinateur, et le pont ne peut ni lire ni forger le trafic.

Le pont est un outil Linux. Il retransmet chaque paquet de la carte vers le domaine UDP et chaque paquet reçu sur le domaine vers la carte : le nœud de la carte apparaît donc dans `tulpa link graph` comme n’importe quel autre, et topics, services et paramètres fonctionnent dans les deux sens. Une trame série est `COBS(id du nœud destinataire : u64, 0 pour tous | paquet | CRC-16/CCITT)` suivie d’un octet nul.

`examples/firmware_vm` est un programme complet : un arbre de comportement, une machine à états et un nœud, qui tourne sans modification sur le simulateur et sur un Pico.

## Limites

- Le firmware compilé statiquement n’a pas de nœud ; un programme firmware qui importe `std/link` tourne sur la VM Tulpa (voir ci-dessous).
- Les nœuds firmware ne chiffrent qu’avec ChaCha20-Poly1305 (AES-GCM est réservé à l’hôte), et une carte a besoin que son identité soit intégrée à la compilation (voir [Firmware](#firmware)).
- Un datagramme transporte un message : un message doit donc tenir dans 64 Kio.
