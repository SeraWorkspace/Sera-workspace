# Stability and compatibility

<div class="lang-en">

You can upgrade SeraPlot without rewriting your charts. This page says which names are safe to
build on, what can move between two versions, and which systems each package runs on.

## In short

| Your question | Answer |
|---|---|
| Will my code still run after an upgrade? | Yes, if it uses the public names below. A renamed function keeps its old name |
| Will my charts look exactly the same? | Not always. Colours, spacing and default values can improve in a minor version |
| Can I read the generated HTML? | Only through the classes and attributes listed under [HTML hooks](#html-hooks) |
| Which version gets security fixes? | The latest one only |

To freeze the look of your charts, pin the version:

```bash
pip install "seraplot=={{latest SeraWorkspace/Sera-workspace}}"
```

## Public names

| Language | What you can rely on |
|---|---|
| Python | every name of `seraplot` that does not start with `_`, with its methods and keywords |
| JavaScript | `call`, `Chart` and the other exports of the npm package |
| C# | the public members of `SeraPlot.Api` and `SeraPlot.Chart` |
| Java | the public methods of `Api` and `Chart` in `io.github.feur25.seraplot` |
| C++ | the `seraplot` namespace of `chart.hpp` and `seraplot.g.h` |
| C | the `sera_*` functions and `seraplot_free` |

In every language, the keywords (`labels`, `values`, `palette`, ...), the chart families, their
variants and all their aliases are public too.

These names are written down in
[`public_api.json`](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/api/public_api.json).
Every change to the code is compared with that file, and the check fails when a name, a keyword or
an alias disappears, or when a signature stops accepting what it accepted before.

### Spelling

`call` finds a chart by any of its spellings, so the same name works from every language:

```js
call("build_bar", json)
call("buildBar", json)
call("BuildBar", json)
call("bar", json)
```

In Python, use the snake_case names: `sp.bar(...)` or `sp.build_bar(...)`.

### HTML hooks

These names stay the same in the generated page, so your own CSS or script can use them:

| Hook | Marks |
|---|---|
| `sp-bg` | the background |
| `sp-ttl` | the title |
| `sp-xl`, `sp-yl` | the axis titles |
| `sp-xt`, `sp-yt` | the axis labels |
| `sp-gl` | the grid lines |
| `sp-val` | the values in tooltips and value labels |
| `data-idx` | the position of a mark in your data |
| `data-series` | the series a mark belongs to |

A chart only carries the hooks it needs. 3D charts and very large datasets are drawn on a canvas,
where the marks are not HTML elements.

### Memory in C and C++

Release a string returned by a `sera_*` function with `seraplot_free`, and a chart with
`sera_chart_free`. The C#, Java and C++ classes do it for you.

## What can change at any time

- names that start with `_`, and the Rust code itself;
- everything else in the generated HTML: its structure, CSS, scripts, coordinates and exact bytes;
- the text of messages and of `docs()`.

## Version numbers

SeraPlot uses three numbers, `MAJOR.MINOR.PATCH`:

| Number | What it can bring |
|---|---|
| **PATCH** | bug fixes |
| **MINOR** | new charts, variants, aliases and options, and a better look or better defaults |
| **MAJOR** | a change that can break your code, with a guide to adapt it |

A Python release can add `.post1`, `.post2` and so on: the same version, with fixes that did not
wait for the next number. npm, NuGet and Maven only receive full versions, so a fix can reach
Python first.

`sp.__version__` gives the engine version, without the `.post` part. For the exact one:

```python
from importlib.metadata import version

version("seraplot")
```

## When a name has to change

A rename keeps the old name as an alias: both work, and you have nothing to do.

Removing a name is the last resort. It then goes through three steps:

1. the documentation and the release notes mark it as deprecated and give its replacement;
2. using it shows a warning for at least one minor version;
3. the next major version removes it.

No public name is deprecated today.

A bug fix is not a breaking change, even if some code relied on the bug.

## Wrong calls

Some mistakes raise an error today: a function or a method that does not exist, or an unknown
option of `sp.config`. Others are still silent: an unknown chart keyword is ignored, and a chart
without usable data comes back empty.

Clear errors are on their way for these cases. A silent mistake that becomes an error counts as a
bug fix, so check your keywords against the page of each chart.

## Languages and systems

| Package | Language | Systems |
|---|---|---|
| PyPI `seraplot` | Python 3.9 to 3.12 | Windows x64, Windows arm64 (3.11 and 3.12), macOS Intel and Apple silicon, Linux x64 and arm64 (glibc 2.17 or musl 1.2 and later) |
| npm `seraplot` | Node.js 18 and later | any system that runs Node.js |
| NuGet `SeraPlot` | .NET Framework 4.8, .NET 6 to 10 | Windows x64 |
| Maven `io.github.feur25:seraplot` | Java 8 and later | Windows x64, Linux x64, macOS Intel |
| Native library, for C and C++ | any C++ compiler | Windows, macOS and Linux, x64 and arm64 |

The native libraries are attached to each
[GitHub release](https://github.com/SeraWorkspace/Sera-workspace/releases), and their headers are
in [`v2/cpp/include`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/v2/cpp/include).
On another system, `pip` builds SeraPlot from its source and needs Rust.

What is tested, and when:

| Moment | Tests |
|---|---|
| Every change to the code | the test suite on Windows and Linux |
| Every Python release | the package is installed and run on Windows x64, macOS Apple silicon, and Linux x64 and arm64 |
| Every npm release | the package is loaded on Node.js 18, 20, 22 and 24 |

Windows arm64 and macOS Intel packages are built, but not run, before a release.

## Report a break

If an upgrade breaks a public name, it is a bug:
[open an issue](https://github.com/SeraWorkspace/Sera-workspace/issues/new/choose) with the two
versions and a few lines of code. For a security problem, follow the
[security policy](https://github.com/SeraWorkspace/Sera-workspace/security/policy) instead.

</div>

<div class="lang-fr">

Vous pouvez mettre SeraPlot à jour sans réécrire vos graphiques. Cette page dit sur quels noms
vous appuyer, ce qui peut bouger entre deux versions, et sur quels systèmes chaque paquet
fonctionne.

## En bref

| Votre question | Réponse |
|---|---|
| Mon code marchera-t-il après une mise à jour ? | Oui, s'il utilise les noms publics ci-dessous. Une fonction renommée garde son ancien nom |
| Mes graphiques seront-ils exactement les mêmes ? | Pas toujours. Couleurs, espacements et valeurs par défaut peuvent s'améliorer dans une version mineure |
| Puis-je lire le HTML généré ? | Seulement par les classes et attributs listés dans [Repères HTML](#reperes-html) |
| Quelle version reçoit les correctifs de sécurité ? | La dernière, uniquement |

Pour figer l'apparence de vos graphiques, fixez la version :

```bash
pip install "seraplot=={{latest SeraWorkspace/Sera-workspace}}"
```

## Noms publics

| Langage | Ce sur quoi vous pouvez compter |
|---|---|
| Python | tous les noms de `seraplot` qui ne commencent pas par `_`, avec leurs méthodes et mots-clés |
| JavaScript | `call`, `Chart` et les autres exports du paquet npm |
| C# | les membres publics de `SeraPlot.Api` et `SeraPlot.Chart` |
| Java | les méthodes publiques de `Api` et `Chart` dans `io.github.feur25.seraplot` |
| C++ | l'espace de noms `seraplot` de `chart.hpp` et `seraplot.g.h` |
| C | les fonctions `sera_*` et `seraplot_free` |

Dans tous les langages, les mots-clés (`labels`, `values`, `palette`, ...), les familles de
graphiques, leurs variantes et tous leurs alias sont publics aussi.

Ces noms sont écrits dans
[`public_api.json`](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/api/public_api.json).
Chaque changement du code est comparé à ce fichier, et le contrôle échoue si un nom, un mot-clé ou
un alias disparaît, ou si une signature n'accepte plus ce qu'elle acceptait.

### Écriture des noms

`call` retrouve un graphique dans toutes ses écritures : le même nom marche depuis chaque langage.

```js
call("build_bar", json)
call("buildBar", json)
call("BuildBar", json)
call("bar", json)
```

En Python, utilisez les noms en snake_case : `sp.bar(...)` ou `sp.build_bar(...)`.

### Repères HTML {#reperes-html}

Ces noms restent les mêmes dans la page générée : votre propre CSS ou script peut s'en servir.

| Repère | Ce qu'il marque |
|---|---|
| `sp-bg` | le fond |
| `sp-ttl` | le titre |
| `sp-xl`, `sp-yl` | les titres des axes |
| `sp-xt`, `sp-yt` | les étiquettes des axes |
| `sp-gl` | les lignes de la grille |
| `sp-val` | les valeurs des infobulles et des étiquettes |
| `data-idx` | la position d'un élément dans vos données |
| `data-series` | la série à laquelle un élément appartient |

Un graphique ne porte que les repères utiles. La 3D et les très grands jeux de données sont
dessinés sur un canvas, où les éléments ne sont pas des balises HTML.

### Mémoire en C et C++

Libérez une chaîne renvoyée par une fonction `sera_*` avec `seraplot_free`, et un graphique avec
`sera_chart_free`. Les classes C#, Java et C++ le font pour vous.

## Ce qui peut changer à tout moment

- les noms qui commencent par `_`, et le code Rust lui-même ;
- tout le reste du HTML généré : sa structure, son CSS, ses scripts, ses coordonnées et ses octets
  exacts ;
- le texte des messages et de `docs()`.

## Numéros de version

SeraPlot utilise trois nombres, `MAJEUR.MINEUR.CORRECTIF` :

| Nombre | Ce qu'il peut apporter |
|---|---|
| **CORRECTIF** | des corrections de bugs |
| **MINEUR** | de nouveaux graphiques, variantes, alias et options, une meilleure apparence ou de meilleures valeurs par défaut |
| **MAJEUR** | un changement qui peut casser votre code, avec un guide pour l'adapter |

Une version Python peut ajouter `.post1`, `.post2` et ainsi de suite : la même version, avec des
corrections qui n'ont pas attendu le numéro suivant. npm, NuGet et Maven ne reçoivent que les
versions complètes : une correction peut donc arriver d'abord en Python.

`sp.__version__` donne la version du moteur, sans la partie `.post`. Pour la version exacte :

```python
from importlib.metadata import version

version("seraplot")
```

## Quand un nom doit changer

Un renommage garde l'ancien nom en alias : les deux marchent, et vous n'avez rien à faire.

Supprimer un nom est le dernier recours. Il passe alors par trois étapes :

1. la documentation et les notes de version le signalent comme déprécié et donnent son
   remplaçant ;
2. l'utiliser affiche un avertissement pendant au moins une version mineure ;
3. la version majeure suivante le supprime.

Aucun nom public n'est déprécié aujourd'hui.

Une correction de bug n'est pas un changement cassant, même si du code s'appuyait sur le bug.

## Appels erronés

Certaines erreurs sont signalées aujourd'hui : une fonction ou une méthode qui n'existe pas, ou
une option inconnue de `sp.config`. D'autres restent silencieuses : un mot-clé de graphique inconnu
est ignoré, et un graphique sans données utilisables revient vide.

Des erreurs claires arrivent pour ces cas. Une erreur silencieuse qui devient explicite compte
comme une correction de bug : vérifiez vos mots-clés sur la page de chaque graphique.

## Langages et systèmes

| Paquet | Langage | Systèmes |
|---|---|---|
| PyPI `seraplot` | Python 3.9 à 3.12 | Windows x64, Windows arm64 (3.11 et 3.12), macOS Intel et Apple silicon, Linux x64 et arm64 (glibc 2.17 ou musl 1.2 et plus) |
| npm `seraplot` | Node.js 18 et plus | tout système qui exécute Node.js |
| NuGet `SeraPlot` | .NET Framework 4.8, .NET 6 à 10 | Windows x64 |
| Maven `io.github.feur25:seraplot` | Java 8 et plus | Windows x64, Linux x64, macOS Intel |
| Bibliothèque native, pour C et C++ | tout compilateur C++ | Windows, macOS et Linux, x64 et arm64 |

Les bibliothèques natives sont jointes à chaque
[version sur GitHub](https://github.com/SeraWorkspace/Sera-workspace/releases), et leurs en-têtes
sont dans [`v2/cpp/include`](https://github.com/SeraWorkspace/Sera-workspace/tree/main/v2/cpp/include).
Sur un autre système, `pip` compile SeraPlot depuis ses sources et a besoin de Rust.

Ce qui est testé, et quand :

| Moment | Tests |
|---|---|
| À chaque changement du code | la suite de tests sous Windows et Linux |
| À chaque version Python | le paquet est installé et exécuté sous Windows x64, macOS Apple silicon, Linux x64 et arm64 |
| À chaque version npm | le paquet est chargé avec Node.js 18, 20, 22 et 24 |

Les paquets Windows arm64 et macOS Intel sont construits, mais pas exécutés, avant une version.

## Signaler une rupture

Si une mise à jour casse un nom public, c'est un bug :
[ouvrez un ticket](https://github.com/SeraWorkspace/Sera-workspace/issues/new/choose) avec les
deux versions et quelques lignes de code. Pour un problème de sécurité, suivez plutôt la
[politique de sécurité](https://github.com/SeraWorkspace/Sera-workspace/security/policy).

</div>
