# Save and share a configuration

<div class="lang-en">

Settle your fonts, colours and options once with `sp.config(...)`, save them to a file, and load
that file in any other project. The charts come out the same.

## From one project to another

In project X, save the settings:

```python
import seraplot as sp

sp.config(
    font="Georgia",
    gridlines=True,
    palette=[0x0B2A5B, 0xD9793A, 0x4F9A8B],
)

sp.save_config("brand.json")
```

Copy `brand.json` into project Y, then load it before drawing:

```python
import seraplot as sp

sp.load_config("brand.json")

sp.bar("Sales", labels=["Q1", "Q2", "Q3"], values=[120, 180, 150])
```

`load_config` returns `True` when the file was found and `False` when it was not. Commit the file
with the project and the whole team draws with the same look.

## Several configurations

Save as many files as you want, one per brand, client or medium:

```python
sp.config(font="Georgia", gridlines=True)
sp.save_config("report.json")

sp.reset_config()

sp.config(font="Arial", background="#0f172a")
sp.save_config("slides.json")
```

`reset_config()` puts every setting back to its default. Call it before you load another file too:
loading adds to the current settings, it does not clear them.

## By name, without a path

> From SeraPlot 2.9.0.

Give a name instead of a path and SeraPlot keeps the file for you, in `~/.seraplot/configs`. Every
project on the computer can then load it:

```python
sp.save_config(name="brand")

sp.list_configs()

sp.load_config(name="brand")
```

`list_configs()` returns the saved names, here `["brand"]`.

## Load it every time

Without a path or a name, `sp.save_config()` writes `~/.seraplot/config.json`. SeraPlot reads that
file each time it is imported, so these settings apply to every project on this computer.

To stop it, delete the file.

## The version of SeraPlot

Use the same SeraPlot version in both projects to get the same drawing: a newer version can improve
a default you did not set.

From 2.9.0, the file remembers the version that wrote it. Loading it with another version works and
shows a warning, and a setting that version does not know is left out. In earlier versions, an
unknown setting raises a `TypeError`.

## What the file holds

| Saved | Not saved |
|---|---|
| every option given to `sp.config(...)` | `sp.theme(...)` and `sp.set_background(...)` |
| your own function names, added with `sp.config.add_alias(...)` | the methods chained on one chart |

To keep a background or a palette, pass it to `sp.config(...)`. The file is plain JSON, and you can
read it or edit it by hand:

```json
{
  "seraplot": "2.9.0",
  "visual": {
    "font": "Georgia",
    "gridlines": true
  },
  "aliases": {}
}
```

Saving configurations is available in Python.

</div>

<div class="lang-fr">

Réglez une fois vos polices, couleurs et options avec `sp.config(...)`, enregistrez-les dans un
fichier, puis chargez ce fichier dans n'importe quel autre projet. Les graphiques sont les mêmes.

## D'un projet à un autre

Dans le projet X, enregistrez les réglages :

```python
import seraplot as sp

sp.config(
    font="Georgia",
    gridlines=True,
    palette=[0x0B2A5B, 0xD9793A, 0x4F9A8B],
)

sp.save_config("brand.json")
```

Copiez `brand.json` dans le projet Y, puis chargez-le avant de dessiner :

```python
import seraplot as sp

sp.load_config("brand.json")

sp.bar("Ventes", labels=["T1", "T2", "T3"], values=[120, 180, 150])
```

`load_config` renvoie `True` si le fichier existe, `False` sinon. Ajoutez le fichier au dépôt du
projet et toute l'équipe dessine avec la même apparence.

## Plusieurs configurations

Enregistrez autant de fichiers que vous voulez, un par marque, client ou support :

```python
sp.config(font="Georgia", gridlines=True)
sp.save_config("rapport.json")

sp.reset_config()

sp.config(font="Arial", background="#0f172a")
sp.save_config("diapos.json")
```

`reset_config()` remet tous les réglages à leur valeur par défaut. Appelez-la aussi avant de
charger un autre fichier : un chargement s'ajoute aux réglages en cours, il ne les efface pas.

## Par nom, sans chemin

> À partir de SeraPlot 2.9.0.

Donnez un nom à la place d'un chemin et SeraPlot range le fichier pour vous, dans
`~/.seraplot/configs`. Tous les projets de l'ordinateur peuvent alors le charger :

```python
sp.save_config(name="brand")

sp.list_configs()

sp.load_config(name="brand")
```

`list_configs()` renvoie les noms enregistrés, ici `["brand"]`.

## La charger à chaque fois

Sans chemin ni nom, `sp.save_config()` écrit `~/.seraplot/config.json`. SeraPlot lit ce fichier à
chaque import : ces réglages valent pour tous les projets de cet ordinateur.

Pour arrêter, supprimez le fichier.

## La version de SeraPlot

Utilisez la même version de SeraPlot dans les deux projets pour obtenir le même dessin : une version
plus récente peut améliorer une valeur par défaut que vous n'avez pas réglée.

À partir de la 2.9.0, le fichier retient la version qui l'a écrit. Le charger avec une autre version
marche et affiche un avertissement, et un réglage que cette version ne connaît pas est laissé de
côté. Dans les versions précédentes, un réglage inconnu lève une `TypeError`.

## Ce que contient le fichier

| Enregistré | Pas enregistré |
|---|---|
| toutes les options données à `sp.config(...)` | `sp.theme(...)` et `sp.set_background(...)` |
| vos propres noms de fonctions, ajoutés avec `sp.config.add_alias(...)` | les méthodes enchaînées sur un graphique |

Pour garder un fond ou une palette, passez-les à `sp.config(...)`. Le fichier est du simple JSON,
que vous pouvez lire ou modifier à la main :

```json
{
  "seraplot": "2.9.0",
  "visual": {
    "font": "Georgia",
    "gridlines": true
  },
  "aliases": {}
}
```

L'enregistrement des configurations existe en Python.

</div>
