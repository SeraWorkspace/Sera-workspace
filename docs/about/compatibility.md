# Compatibility

<div class="lang-en">

SeraPlot draws every chart in one Rust engine. Python, JavaScript, C#, Java and C++ call that same engine, so the same input gives the same file in each of them. This page shows how far that is checked.

## How the table is made

A scheduled run builds the real package of each language on each system and installs it in an empty folder. It then draws:

- every variant of every chart family with its own sample data;
- one chart per family with eight chart methods applied in a row;
- one SVG export and one `chart_info` result per family;
- every chart method on a 2D chart, a 3D chart, a map and a page of charts.

Each file is saved by the language itself, in a folder whose name has a space, accents and Japanese characters. It is then compared byte for byte with the file drawn by the Rust engine on Linux. The table is written from the results of that run.

## Results

<!-- compatibility:en -->
<!-- /compatibility:en -->

</div>

<div class="lang-fr">

SeraPlot dessine tous les graphiques dans un seul moteur Rust. Python, JavaScript, C#, Java et C++ appellent ce même moteur, donc les mêmes données donnent le même fichier dans chacun. Cette page montre jusqu'où c'est vérifié.

## Comment le tableau est produit

Une exécution planifiée construit le vrai paquet de chaque langage sur chaque système et l'installe dans un dossier vide. Elle dessine ensuite :

- chaque variante de chaque famille avec ses propres données d'exemple ;
- un graphique par famille avec huit méthodes appliquées à la suite ;
- un export SVG et un résultat de `chart_info` par famille ;
- chaque méthode de graphique sur un graphique 2D, un graphique 3D, une carte et une page de graphiques.

Chaque fichier est enregistré par le langage lui-même, dans un dossier dont le nom contient un espace, des accents et des caractères japonais. Il est ensuite comparé octet par octet au fichier dessiné par le moteur Rust sous Linux. Le tableau est écrit à partir des résultats de cette exécution.

## Résultats

<!-- compatibility:fr -->
<!-- /compatibility:fr -->

</div>
