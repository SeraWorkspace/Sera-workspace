# Stability and compatibility

<div class="lang-en">

What you can build on, what may change at any time, and how a change is announced.

## Public interface

A name listed here keeps working. The full list of names is recorded in
[`tools/api/public_api.json`](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/api/public_api.json),
and continuous integration rejects a change that removes or changes one of them.

| Language | What is public |
|---|---|
| Python | every name of `seraplot` that does not start with `_`: chart functions, classes such as `Chart`, `Canvas` and `SeraDFrame`, their methods and their signatures |
| JavaScript (Node.js) | `call`, `Chart`, the chart functions in camelCase (`buildBar`, ...), `applyChartMethod`, `chartMethods`, `list`, `params`, `chartVariants`, `docs`, the `alias*` functions and the other exports of the package |
| C# | the public members of `SeraPlot.Api` and `SeraPlot.Chart` |
| Java | the public methods of `io.github.feur25.seraplot.Api` and `Chart` |
| C++ | the `seraplot` namespace and `seraplot::Chart` in `chart.hpp` and `seraplot.g.h` |
| C ABI | the `sera_*` functions and `seraplot_free` |

Across all languages the following are public too:

- **Keywords** of the chart functions (`labels`, `values`, `series`, `palette`, `variant`, ...)
  and the parameters of the chart methods.
- **Aliases** of functions, chart methods, variants, themes, scenes and map regions. Looking a
  function or method up by name also accepts its PascalCase and camelCase spellings, which is how
  `Call("BuildBar", ...)` and `call("ShowGrid")` work from C#.
- **Registries**: the families, variants and aliases returned by `chart_variants()`, and the shape
  of that answer: `{family: {default, kind, variants: [{key, aliases}]}}`.
- **HTML hooks**: the classes `sp-bg`, `sp-ttl`, `sp-xl`, `sp-yl`, `sp-xt`, `sp-yt`, `sp-gl`,
  `sp-val` and the attributes `data-idx` and `data-series`. Their names are stable. Not every
  chart carries every hook: 3D charts and large datasets are drawn on a canvas.

### Memory in C and C++

A string returned by a `sera_*` function is released with `seraplot_free`. A chart handle is
released with `sera_chart_free`. The C#, Java and C++ wrappers do this for you.

## Not public

These can change in any version:

- names starting with `_`;
- the Rust crate and its modules;
- the rest of the generated HTML: element structure, inline CSS and JavaScript, runtime functions
  such as `window.__sp3dCfg_*` and `sp_apply_*`, coordinates and exact bytes;
- the text of error messages and of messages printed to standard error;
- the descriptions returned by `docs()`;
- the chart audit and the other build features used for development.

## Versions

SeraPlot follows [Semantic Versioning](https://semver.org/), `MAJOR.MINOR.PATCH`. All five
packages carry the version of the engine; a PyPI release can add a `.postN` suffix.

- **PATCH**: bug fixes.
- **MINOR**: additions, such as new charts, variants, aliases and optional keywords.
- **MAJOR**: may contain breaking changes, with a migration note.

## Breaking changes

These are breaking:

- removing or renaming a public name without keeping the old one as an alias;
- removing a keyword or a parameter, or narrowing the type it accepts;
- changing a default value or the order of positional parameters;
- changing what a chart shows for the same input, other than to fix a bug.

These are not:

- a new function, variant, alias or optional keyword;
- a bug fix, including one that changes how a chart looks;
- a change to anything listed under *Not public*;
- a performance improvement.

## Deprecations

A rename keeps the old name as an alias, so both work and nothing is deprecated.

A name is removed only when keeping it is impossible, and only after these steps:

1. it is marked as deprecated in the documentation, with its replacement, and in the release notes;
2. calling it emits a warning (`DeprecationWarning` in Python) for at least one minor version;
3. it is removed in the next major version.

No public name is deprecated today. The engine has no deprecation warning yet, so it is added
before the first name goes through these steps.

Changes are announced in the
[GitHub release notes](https://github.com/SeraWorkspace/Sera-workspace/releases).

## Supported languages and platforms

| Package | Language versions | Platforms |
|---|---|---|
| PyPI `seraplot` | CPython 3.9 to 3.12 | Linux x86_64 and aarch64 (glibc 2.17+ and musl 1.2+), Windows x64, Windows arm64 (3.11 and 3.12), macOS (Intel and Apple silicon). A source distribution is published for building elsewhere |
| npm `seraplot` | Node.js 18+ (18, 20, 22 and 24 are tested) | any platform that runs Node.js (WebAssembly) |
| NuGet `SeraPlot` | .NET Framework 4.8, .NET 6 to 10 | Windows x64 |
| Maven `io.github.feur25:seraplot` | Java 8+ | Windows x64, Linux x64, macOS x64 |
| C++ header and native library | a C++ compiler | Linux, Windows and macOS, x64 and arm64, as files of the GitHub release |

The table lists what the published packages contain. Pull requests are tested on Linux and
Windows; macOS and arm64 are only built by the build and release workflows.

Security fixes go to the latest release only.

## Bad input

What happens today, so you can guard your own code:

| Input | Result |
|---|---|
| a second positional argument to a chart function | `TypeError` in Python |
| an unknown keyword or a wrong type passed to a chart method | `TypeError` in Python |
| an unknown attribute or chart method | `AttributeError` in Python, an exception from `Chart.Call` in C#, Java and C++; JavaScript returns the chart unchanged |
| an unknown function name passed to `call` | an empty string (JavaScript, C#, Java), a null pointer (C) |
| an unknown keyword passed to a chart function | ignored |
| an unknown variant | the family's default variant |
| `NaN` or infinite values | drawn as 0 |
| `None` inside the values, missing data, or data of the wrong type | an empty chart, sometimes with a message on standard error |
| lists of different lengths | no error; check the lengths yourself |

Turning a silent result into an explicit error is a bug fix, not a breaking change.

</div>

<div class="lang-fr">

Ce sur quoi vous pouvez construire, ce qui peut changer à tout moment, et comment un changement est
annoncé.

## Interface publique

Un nom listé ici continue de fonctionner. La liste complète est enregistrée dans
[`tools/api/public_api.json`](https://github.com/SeraWorkspace/Sera-workspace/blob/main/tools/api/public_api.json),
et l'intégration continue refuse un changement qui en supprime ou en modifie un.

| Langage | Ce qui est public |
|---|---|
| Python | tous les noms de `seraplot` qui ne commencent pas par `_` : fonctions de graphiques, classes comme `Chart`, `Canvas` et `SeraDFrame`, leurs méthodes et leurs signatures |
| JavaScript (Node.js) | `call`, `Chart`, les fonctions de graphiques en camelCase (`buildBar`, ...), `applyChartMethod`, `chartMethods`, `list`, `params`, `chartVariants`, `docs`, les fonctions `alias*` et les autres exports du paquet |
| C# | les membres publics de `SeraPlot.Api` et `SeraPlot.Chart` |
| Java | les méthodes publiques de `io.github.feur25.seraplot.Api` et `Chart` |
| C++ | l'espace de noms `seraplot` et `seraplot::Chart` dans `chart.hpp` et `seraplot.g.h` |
| ABI C | les fonctions `sera_*` et `seraplot_free` |

Dans tous les langages, sont aussi publics :

- les **mots-clés** des fonctions de graphiques (`labels`, `values`, `series`, `palette`,
  `variant`, ...) et les paramètres des méthodes de graphique ;
- les **alias** des fonctions, méthodes, variantes, thèmes, scènes et régions de carte. La
  recherche d'une fonction ou d'une méthode par son nom accepte aussi ses écritures PascalCase et
  camelCase, ce qui permet `Call("BuildBar", ...)` et `call("ShowGrid")` depuis C# ;
- les **registres** : les familles, variantes et alias renvoyés par `chart_variants()`, et la forme
  de cette réponse : `{famille: {default, kind, variants: [{key, aliases}]}}` ;
- les **points d'accroche HTML** : les classes `sp-bg`, `sp-ttl`, `sp-xl`, `sp-yl`, `sp-xt`,
  `sp-yt`, `sp-gl`, `sp-val` et les attributs `data-idx` et `data-series`. Leurs noms sont stables.
  Chaque graphique ne les porte pas tous : la 3D et les grands jeux de données sont dessinés sur un
  canvas.

### Mémoire en C et C++

Une chaîne renvoyée par une fonction `sera_*` se libère avec `seraplot_free`. Un handle de
graphique se libère avec `sera_chart_free`. Les surcouches C#, Java et C++ le font pour vous.

## Ce qui n'est pas public

Ces éléments peuvent changer dans n'importe quelle version :

- les noms commençant par `_` ;
- la crate Rust et ses modules ;
- le reste du HTML généré : structure des éléments, CSS et JavaScript intégrés, fonctions
  d'exécution comme `window.__sp3dCfg_*` et `sp_apply_*`, coordonnées et octets exacts ;
- le texte des messages d'erreur et des messages écrits sur la sortie d'erreur ;
- les descriptions renvoyées par `docs()` ;
- l'audit des graphiques et les autres options de compilation réservées au développement.

## Versions

SeraPlot suit le [versionnage sémantique](https://semver.org/lang/fr/),
`MAJEUR.MINEUR.CORRECTIF`. Les cinq paquets portent la version du moteur ;
une publication PyPI peut y ajouter un suffixe `.postN`.

- **CORRECTIF** : corrections de bugs.
- **MINEUR** : ajouts, comme de nouveaux graphiques, variantes, alias et mots-clés optionnels.
- **MAJEUR** : peut contenir des changements cassants, avec une note de migration.

## Changements cassants

Sont cassants :

- supprimer ou renommer un nom public sans garder l'ancien en alias ;
- supprimer un mot-clé ou un paramètre, ou restreindre le type qu'il accepte ;
- changer une valeur par défaut ou l'ordre des paramètres positionnels ;
- changer ce qu'un graphique montre pour les mêmes données, hors correction d'un bug.

Ne le sont pas :

- une nouvelle fonction, variante, un nouvel alias ou mot-clé optionnel ;
- une correction de bug, même si elle change l'apparence d'un graphique ;
- un changement de ce qui est listé dans *Ce qui n'est pas public* ;
- un gain de performance.

## Dépréciations

Un renommage garde l'ancien nom en alias : les deux fonctionnent et rien n'est déprécié.

Un nom n'est supprimé que s'il est impossible de le garder, et seulement après ces étapes :

1. il est signalé comme déprécié dans la documentation, avec son remplacement, et dans les notes de
   version ;
2. l'appeler émet un avertissement (`DeprecationWarning` en Python) pendant au moins une version
   mineure ;
3. il est supprimé dans la version majeure suivante.

Aucun nom public n'est déprécié aujourd'hui. Le moteur n'a pas encore d'avertissement de
dépréciation : il sera ajouté avant qu'un premier nom suive ces étapes.

Les changements sont annoncés dans les
[notes de version GitHub](https://github.com/SeraWorkspace/Sera-workspace/releases).

## Langages et plateformes pris en charge

| Paquet | Versions du langage | Plateformes |
|---|---|---|
| PyPI `seraplot` | CPython 3.9 à 3.12 | Linux x86_64 et aarch64 (glibc 2.17+ et musl 1.2+), Windows x64, Windows arm64 (3.11 et 3.12), macOS (Intel et Apple silicon). Une distribution source est publiée pour compiler ailleurs |
| npm `seraplot` | Node.js 18+ (18, 20, 22 et 24 sont testés) | toute plateforme qui exécute Node.js (WebAssembly) |
| NuGet `SeraPlot` | .NET Framework 4.8, .NET 6 à 10 | Windows x64 |
| Maven `io.github.feur25:seraplot` | Java 8+ | Windows x64, Linux x64, macOS x64 |
| En-tête C++ et bibliothèque native | un compilateur C++ | Linux, Windows et macOS, x64 et arm64, en fichiers de la release GitHub |

Le tableau liste ce que contiennent les paquets publiés. Les pull requests sont testées sous Linux
et Windows ; macOS et arm64 ne sont construits que par les workflows de build et de publication.

Les correctifs de sécurité ne concernent que la dernière version.

## Entrées incorrectes

Le comportement actuel, pour protéger votre propre code :

| Entrée | Résultat |
|---|---|
| un deuxième argument positionnel à une fonction de graphique | `TypeError` en Python |
| un mot-clé inconnu ou un mauvais type passé à une méthode de graphique | `TypeError` en Python |
| un attribut ou une méthode de graphique inconnus | `AttributeError` en Python, une exception de `Chart.Call` en C#, Java et C++ ; JavaScript renvoie le graphique inchangé |
| un nom de fonction inconnu passé à `call` | une chaîne vide (JavaScript, C#, Java), un pointeur nul (C) |
| un mot-clé inconnu passé à une fonction de graphique | ignoré |
| une variante inconnue | la variante par défaut de la famille |
| des valeurs `NaN` ou infinies | dessinées comme 0 |
| `None` dans les valeurs, des données absentes ou d'un mauvais type | un graphique vide, parfois avec un message sur la sortie d'erreur |
| des listes de longueurs différentes | aucune erreur ; vérifiez les longueurs vous-même |

Transformer un résultat silencieux en erreur explicite est une correction de bug, pas un changement
cassant.

</div>
