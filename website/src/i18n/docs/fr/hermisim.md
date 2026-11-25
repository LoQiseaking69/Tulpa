# Visite de l’IDE

> [!NOTE]
> .RAV IDE s’appelait **HermiSim** jusqu’à la version 2.3. La version 2.4 met à niveau une installation HermiSim sur place et conserve les projets et réglages existants.

.RAV IDE est un atelier d’ingénierie pour écrire du logiciel robotique en Tulpa et le tester dans une seule fenêtre : physique MuJoCo pilotée en lock-step depuis des programmes Tulpa, modèles RTL au cycle près dans un visualiseur de chronogrammes, cartes décrites en code, et télémétrie en direct.

![.RAV IDE exécutant le projet Morty dans le co-simulateur](../assets/img/screens/02_cosim.webp)

## Disposition

| Zone | Contenu |
|---|---|
| **Barre d’outils** | La liste des cibles (fichier courant ou configuration d’exécution du projet), **▶ Run**, **■ Stop**, **Test**, **Verify**, **Build**, **Diagram** et le curseur de vitesse de la simulation. |
| **Explorateur / Plan** | L’arborescence du projet et un plan des constantes, fonctions, structures et machines (avec leurs états) du fichier ouvert. |
| **Éditeur** | Éditeur Tulpa à onglets avec coloration syntaxique et client de serveur de langage. |
| **Simulateur** | La vue MuJoCo, le temps simulé et le nombre de pas, les contrôles de caméra et les boutons **Shove**. Un onglet **Sensors** se trouve à côté. |
| **Panneau inférieur** | **Console**, **Tulpa Terminal**, **Problems**, **Telemetry** et **Logs**. |
| **Barre d’état** | État d’exécution, texte de `tlm::status`, backend, position du curseur et version de la chaîne d’outils. |

## Éditeur

- Coloration syntaxique des fichiers `.rav` et `.tlp`.
- Un client pour `tulpa lsp` : diagnostics en direct (y compris les incohérences d’unités), survol, complétion, suggestions pour les noms non définis, symboles du document et aller à la définition.
- Plan, rechercher/remplacer et onglets multiples.

![L’éditeur avec diagnostics et plan](../assets/img/screens/01_editor.webp)

## Exécuter du code

Un seul bouton **▶ Run** exécute ce qui est sélectionné dans la liste des cibles :

- **Current file** exécute le fichier ouvert. Si le programme appelle `cosim::connect()`, une session MuJoCo démarre automatiquement.
- Une **configuration d’exécution du projet** issue de `ravide.json`. Voir [Projets et configurations d’exécution](projects.md).

Les boutons **Test**, **Verify**, **Build**, **Native** et **Diagram** de la barre d’outils correspondent à `tulpa test`, `tulpa verify`, `tulpa build`, Run Natively et au visualiseur de machines.

Avec Tulpa 3.3 ou plus récent, le menu **Run** propose aussi ces commandes :

- **Run Natively** (Ctrl+Shift+F5) compile tout le programme avec `tulpa build --target sim --exe` et lance l’exécutable dans la console.
- **Build Firmware for Board…** (Ctrl+Shift+B) vous fait choisir une cible comme RP2040, ESP32, ESP32-S2/S3/C3/C6, Cortex-M ou RISC-V, puis lance `tulpa build --target`.
- **New Firmware Project…** crée un projet Pico SDK ou ESP-IDF avec `tulpa new` et l’ouvre.

Ces commandes nécessitent clang 14 ou plus récent. Voir [Cibles natives et embarquées](embedded.md).

Avec Tulpa 3.4 ou plus récent (.RAV IDE 2.2) :

- **Prove Contracts** (Ctrl+Alt+P, ou le bouton **Prove** de la barre d’outils) lance `tulpa prove` sur le fichier courant. Le panneau **Proofs** liste chaque obligation par fonction, marquée prouvée, réfutée (avec le contre-exemple) ou non prouvée. Double-cliquez sur une ligne pour aller au code. Voir [Prouver la sûreté](safety.md).
- **Deploy Project to Board…** lance `tulpa deploy` sur le projet firmware ouvert. Choisissez un essai à blanc, la compilation seule, ou la compilation et le flashage. Voir [Simulation et vérification](simulation.md).
- **Bundle Standalone Executable** lance `tulpa bundle`, qui produit un exécutable unique contenant tout le langage.
- Le panneau **Network** liste les nœuds [Tulpa Link](link.md) de votre réseau local avec leurs topics et services. Choisissez le domaine, puis appuyez sur Refresh ou cochez l’actualisation automatique.

Avec Tulpa 3.5 ou plus récent (.RAV IDE 2.3) :

- **Build Firmware for Board…** accepte n’importe quel programme. Celui qui tient dans le compilateur statique devient du code natif ; les autres sont compilés sur la VM Tulpa pour firmware. La sortie du build indique lequel (`dynamic tier: …`). Voir [tout le langage sur un microcontrôleur](embedded.md#the-whole-language-on-a-microcontroller).
- **Run on the Firmware VM** (Ctrl+Alt+F5) compile le fichier courant sur cette même VM pour la carte simulée et l’exécute : vous voyez ce que fera la carte avant de la flasher.
- **Link Bridge to Board…** lance `tulpa link bridge` sur un port série (hôtes Linux). Une carte dont le nœud Tulpa Link utilise son UART apparaît alors dans le panneau **Network**. Arrêtez-le avec **Stop**.
- Le projet **Firmware VM lab** de la page d’accueil contient un rover avec un arbre de comportement, une machine à états et un nœud Tulpa Link, avec des configurations d’exécution pour l’interpréteur, la VM pour firmware et un firmware pour un Pico et un ESP32-C3.

La page d’accueil ouvre aussi l’**Autonomy lab**, un projet inclus avec un planificateur de missions, une flotte Tulpa Link sur un réseau simulé, un rover simulé à travers des puces émulées et un fichier de contrats à prouver.

## Visualiseurs

| Visualiseur | Ouvre |
|---|---|
| **Telemetry** (panneau inférieur) | Graphiques pyqtgraph en direct alimentés par `tlm::plot`. |
| **Waveforms** (ouvrez un `.vcd`) | Fichiers VCD issus de `std/rtl` (ou de tout simulateur Verilog), avec zoom, défilement, curseur et filtrage des signaux. |
| **State diagrams** (bouton **Diagram**) | Chaque `machine` du fichier courant, avec son code Mermaid. |
| **BOM / netlist** (ouvrez le CSV) | Tableaux pour le CSV exporté par `std/eda`. |

<div class="shots">

![Visualiseur de chronogrammes](../assets/img/screens/03_vcd.webp)

![Diagrammes de machines à états](../assets/img/screens/04_machines.webp)

![Visualiseur de nomenclature](../assets/img/screens/05_bom.webp)

</div>

Voir [Télémétrie et visualiseurs](telemetry.md) pour la façon dont les programmes les alimentent.

## Visualiseur classique

Le visualiseur de modèles d’origine et l’assistant de création de modèles restent disponibles :

⟦CODE 0⟧
