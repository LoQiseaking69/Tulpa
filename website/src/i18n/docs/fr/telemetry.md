# Télémétrie et visualiseurs

Les programmes communiquent avec l’IDE via le module `tlm::`. Quand `TULPA_TELEMETRY=1` est défini (.RAV IDE le définit à chaque exécution), chaque appel affiche sur la sortie standard une ligne `@@tlm {json}` que l’IDE récupère. Sans cela, les appels ne font rien : le même programme reste silencieux en ligne de commande et en CI.

## Appels `tlm::`

| Appel | Effet dans .RAV IDE |
|---|---|
| `tlm::plot(name, value, t=nil)` | Ajoute un échantillon à la série nommée dans **Telemetry**. Sans `t`, l’axe des x est le temps écoulé depuis le démarrage du programme. |
| `tlm::event(name, data)` | Envoie un marqueur ou un événement de journal. |
| `tlm::status(text)` | Remplace le texte de la barre d’état, par exemple `Standing margin=11.1 cm`. |
| `tlm::artifact(path, kind)` | Propose d’ouvrir un fichier produit par le programme : un VCD, un CSV ou une netlist. |
| `tlm::enabled()` | `true` quand la télémétrie est active. |

⟦CODE 0⟧

En ligne de commande, cela n’affiche que `ticks: 5 telemetry: false`. Télémétrie active, le flux que l’IDE analyse ressemble à ceci :

⟦CODE 1⟧

⟦CODE 2⟧

## Panneau de télémétrie

Les séries apparaissent au fil de leur arrivée. Activez-les une par une dans la liste, utilisez **Auto-range** pour réajuster l’échelle et **Clear** pour remettre à zéro entre deux exécutions.

## Visualiseur de chronogrammes

`std/rtl` écrit des fichiers VCD standard avec `sim.trace("out.vcd")`. Ouvrez-les depuis l’explorateur, ou émettez `tlm::artifact("out/governor.vcd", "vcd")` pour que l’IDE propose d’ouvrir le fichier à la fin de l’exécution. Le visualiseur gère le zoom, le défilement, un curseur et le filtrage des signaux, et lit aussi les VCD des simulateurs Verilog.

![Visualiseur de chronogrammes montrant le régulateur de couple de Morty](../assets/img/screens/03_vcd.webp)

## Diagrammes de machines

Appuyez sur **Diagram** dans la barre d’outils pour afficher chaque `machine` du fichier courant sous forme de diagramme d’états, avec un onglet **Mermaid source** à côté. En ligne de commande, `tulpa graph file.rav` affiche les mêmes diagrammes en Mermaid.

## Visualiseur de nomenclature et de netlist

Les cartes écrites avec `std/eda` peuvent exporter une nomenclature, une netlist et une description JSON (`write_bom`, `write_netlist`, `write_json`). Ouvrez le CSV depuis l’explorateur et .RAV IDE l’affiche en tableau : quantité, type, valeur, empreinte, MPN et repères. Les résultats ERC et le budget de puissance s’affichent dans la console quand le programme de la carte s’exécute.

![Visualiseur de nomenclature de la carte mère de Morty](../assets/img/screens/05_bom.webp)
