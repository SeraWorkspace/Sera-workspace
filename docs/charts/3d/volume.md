# Volume 3D

<div class="lang-en">

## Signature

```python
sp.volume(
    title: str,
    x: list[float],
    y: list[float],
    z: list[float],
    field: list[float],
    *,
    isomin: float | None = None,
    isomax: float | None = None,
    surface_count: int = 4,
    opacity: float = 0.28,
    caps: bool = False,
    slices: list[str] | None = None,
    colorscale: str = "viridis",
    x_label: str = "X",
    y_label: str = "Y",
    z_label: str = "Z",
    scene: str | None = None,
    width: int = 900,
    height: int = 560,
) -> Chart
```

Aliases: `sp.volume`, `sp.volume3d`, `sp.volume_chart`, `sp.volumetric`

---

## Description

Volume rendering of a scalar field sampled on the `x` &times; `y` &times; `z` grid (X varies fastest). `surface_count` nested isosurfaces are extracted between `isomin` and `isomax` (inclusive, defaulting to 10 % inside the field's range), each painted with its own level on `colorscale` and drawn translucent so the inner shells stay visible. `caps=True` closes every shell where it meets the grid boundary. `slices=["x", "y", "z"]` adds opaque mid-planes coloured by the field itself. Grids above 64 000 cells are evenly thinned while keeping both ends of every axis, and meshes above 4 000 triangles are drawn through WebGL.

---

## Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `x`, `y`, `z` | `list[float]` | required | Grid coordinates |
| `field` | `list[float]` | required | Scalar values, `len(x) * len(y) * len(z)` entries, X fastest |
| `isomin` / `isomax` | `float` | 10 % inside the range | Lowest and highest shell levels |
| `surface_count` | `int` | `4` | Number of nested shells (1 to 24) |
| `opacity` | `float` | `0.28` | Shell opacity |
| `caps` | `bool` | `False` | Close shells on the grid boundary |
| `slices` | `list[str]` | `None` | Mid-planes to draw: any of `"x"`, `"y"`, `"z"` |
| `colorscale` | `str` | `"viridis"` | Palette for levels and slices |

---

## Example

```python
import seraplot as sp

axis = [i / 23 * 4 - 2 for i in range(24)]
field = [x * x + y * y + z * z for z in axis for y in axis for x in axis]

chart = sp.volume("Radial field", x=axis, y=axis, z=axis, field=field,
                  surface_count=3, slices=["z", "x"])
```

<iframe src="../../previews/volume.html" style="width:100%;height:520px;border:none;border-radius:8px;display:block;background:#0d1117" loading="lazy"></iframe>

<iframe src="../../previews/volume-slices.html" style="width:100%;height:520px;border:none;border-radius:8px;display:block;background:#0d1117;margin-top:12px" loading="lazy"></iframe>

<iframe src="../../previews/volume-dense.html" style="width:100%;height:520px;border:none;border-radius:8px;display:block;background:#0d1117;margin-top:12px" loading="lazy"></iframe>

---

</div>

<div class="lang-fr">

<h2>Signature</h2>

```python
sp.volume(title, x, y, z, field, *, isomin=None, isomax=None, surface_count=4,
          opacity=0.28, caps=False, slices=None, colorscale="viridis", ...) -> Chart
```

Alias : `sp.volume`, `sp.volume3d`, `sp.volume_chart`, `sp.volumetric`

---

<h2>Description</h2>

Rendu volumique d'un champ scalaire échantillonné sur la grille `x` &times; `y` &times; `z` (X varie le plus vite). `surface_count` isosurfaces imbriquées sont extraites entre `isomin` et `isomax` (bornes incluses, par défaut 10 % à l'intérieur de l'étendue du champ), chacune peinte avec son propre niveau sur `colorscale` et dessinée translucide pour que les coques internes restent visibles. `caps=True` ferme chaque coque là où elle touche le bord de la grille. `slices=["x", "y", "z"]` ajoute des plans médians opaques colorés par le champ lui-même. Les grilles de plus de 64 000 cellules sont éclaircies uniformément en gardant les deux extrémités de chaque axe, et les maillages de plus de 4 000 triangles passent par WebGL.

---

<h2>Paramètres</h2>

| Paramètre | Type | Défaut | Description |
|-----------|------|--------|-------------|
| `x`, `y`, `z` | `list[float]` | requis | Coordonnées de la grille |
| `field` | `list[float]` | requis | Valeurs scalaires, `len(x) * len(y) * len(z)` entrées, X le plus rapide |
| `isomin` / `isomax` | `float` | 10 % dans l'étendue | Niveaux de la coque la plus basse et la plus haute |
| `surface_count` | `int` | `4` | Nombre de coques imbriquées (1 à 24) |
| `opacity` | `float` | `0.28` | Opacité des coques |
| `caps` | `bool` | `False` | Fermer les coques sur le bord de la grille |
| `slices` | `list[str]` | `None` | Plans médians à tracer : parmi `"x"`, `"y"`, `"z"` |
| `colorscale` | `str` | `"viridis"` | Palette des niveaux et des coupes |

---

<h2>Exemple</h2>

```python
import seraplot as sp

axis = [i / 23 * 4 - 2 for i in range(24)]
field = [x * x + y * y + z * z for z in axis for y in axis for x in axis]

chart = sp.volume("Champ radial", x=axis, y=axis, z=axis, field=field,
                  surface_count=3, slices=["z", "x"])
```

---

</div>
