# Démarrage rapide

Ce parcours prend une dizaine de minutes. Vous allez écrire un petit programme Tulpa qui utilise des unités, un contrat, une machine à états et une enveloppe de sécurité, l’exécuter sur le backend d’appareils simulés, soumettre ses contrats au fuzzing, puis l’ouvrir dans .RAV IDE.

## 1. Bonjour, monde physique

Créez `conveyor.rav`. Chaque extrait de cette page a été exécuté avec Tulpa 3.5 et la sortie affichée est réelle.

⟦CODE 0⟧

Exécutez-le :

⟦CODE 1⟧

⟦CODE 2⟧

Les unités traversent les calculs, donc `travel_time` renvoie des secondes. Passer un nombre nu là où `[m]` est attendu, ou additionner des mètres et des secondes, provoque une erreur d’exécution avec un message lisible, pas un bug silencieux.

## 2. Ajoutez une machine à états et une enveloppe de sécurité

Ajoutez ceci au même fichier :

⟦CODE 3⟧

Par défaut, chaque appareil dialogue avec le backend **simulateur** déterministe : cela fonctionne donc sur n’importe quelle machine. Ajoutez `--trace` pour voir chaque appel d’appareil, ou `--hw` sur un Raspberry Pi pour piloter de vraies broches.

⟦CODE 4⟧

⟦CODE 5⟧

`tulpa graph` affiche du code Mermaid que vous pouvez coller dans tout Markdown qui rend les diagrammes :

⟦CODE 6⟧

## 3. Laissez Tulpa trouver les bugs pour vous

`tulpa verify` génère des entrées qui satisfont les clauses `require` de chaque fonction, vérifie les clauses `ensure` et réduit tout échec à un contre-exemple minimal.

⟦CODE 7⟧

⟦CODE 8⟧

## 4. Ouvrez-le dans .RAV IDE

1. Lancez .RAV IDE et utilisez **File ▸ Open** pour ouvrir le dossier contenant `conveyor.rav`.
2. Choisissez **current file** dans la liste des cibles et appuyez sur **▶ Run**.
3. Appuyez sur **Diagram** dans la barre d’outils pour voir `Sorter` sous forme de diagramme d’états (avec un onglet **Mermaid source** à côté).
4. Ouvrez **Tulpa Terminal** et essayez `$ verify conveyor.rav`.

Pour piloter un modèle physique, voyez [Co-simulation](cosimulation.md). Le [projet Morty](morty.md) inclus est un exemple complet.

## Pour aller plus loin

- Le [guide du langage](language-guide.md) couvre en détail chaque construction utilisée ci-dessus.
- [Intégration des appareils](device-integration.md) présente le simulateur, `--hw`, l’enregistrement et la relecture, CAN et BLE.
- La [galerie d’exemples](examples.html) propose des programmes exécutables avec leur sortie attendue.
