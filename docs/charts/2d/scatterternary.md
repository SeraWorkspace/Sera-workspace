# Scatter Ternary — Three-Component Composition Plot

<div class="lang-en">

<style>
.sp-cls-rail{display:flex;flex-direction:column;background:linear-gradient(180deg,#0d1426,#070b18);border-right:1px solid #1e293b;padding:18px 0;min-width:18px;transition:min-width .28s;position:relative;z-index:2;border-radius:14px 0 0 14px;overflow:visible}
.sp-cls-toggle{position:absolute;top:-14px;left:8px;padding:5px 9px;background:#1e293b;color:#a5b4fc;border:1px solid #312e81;border-radius:6px;cursor:pointer;font-size:12px;font-weight:700;line-height:1;z-index:5}
.sp-cls-tab{position:relative;display:flex;align-items:center;gap:8px;margin:5px 0 5px -34px;padding:11px 16px 11px 14px;background:linear-gradient(90deg,#1a2540,#0f172a);color:#94a3b8;font-size:12px;font-weight:600;cursor:pointer;border:none;text-align:left;white-space:nowrap;border-radius:8px 0 0 8px;transition:all .25s;clip-path:polygon(0 0,calc(100% - 10px) 0,100% 50%,calc(100% - 10px) 100%,0 100%);min-height:18px}
.sp-cls-tab.sp-cact{background:linear-gradient(90deg,#3730a3,#0f172a);color:#f5f3ff;margin-left:-46px;box-shadow:-3px 0 0 0 #818cf8 inset;font-weight:700;z-index:3}
.sp-cls-tab .sp-cic{font-size:13px;flex-shrink:0;color:#a5b4fc;width:16px;text-align:center}
.sp-cls-tab .sp-clb{display:none}
.sp-cls-body{flex:1;padding:24px 26px 22px;background:#0a0f1c;min-width:0;border-radius:0 14px 14px 0;overflow:hidden}
.sp-variant.sp-von{display:block}
.sp-vmeta{display:flex;flex-wrap:wrap;gap:8px 18px;align-items:center;font-size:13px;color:#94a3b8;margin:6px 0 16px;padding:10px 14px;background:rgba(99,102,241,.06);border-left:3px solid #6366f1;border-radius:0 6px 6px 0}
.sp-vmeta strong{color:#a5b4fc;font-weight:700;margin-right:4px;text-transform:uppercase;font-size:11px}
.sp-vmeta code{background:#1e293b;padding:2px 7px;border-radius:4px;color:#e2e8f0;font-size:12px}
.sp-preview-frame{width:100%;height:520px;border:none;border-radius:10px;display:block;background:#0d1117;margin-top:10px}
</style>
<script>
function spCls(scope,name,btn){var root=document.getElementById(scope);root.querySelectorAll('.sp-variant').forEach(function(s){s.classList.remove('sp-von')});root.querySelectorAll('.sp-cls-tab').forEach(function(b){b.classList.remove('sp-cact')});document.getElementById(scope+'-'+name).classList.add('sp-von');btn.classList.add('sp-cact')}
function spClsTog(id){document.getElementById(id).classList.toggle('sp-open')}
</script>

## Signature

`sp.scatterternary(title, x_values, y_values, z_values, *, variant="basic", x_label="A", y_label="B", z_label="C", **kwargs) -> Chart`

Aliases: `sp.scatterternary`, `sp.scatter_ternary`, `sp.ternary`, `sp.ternary_plot`, `sp.ternary_scatter`, `sp.build_scatter_ternary`

## Description

`sp.scatterternary()` plots three-component compositions (e.g. soil sand/silt/clay, alloy element fractions, poll shares) inside an equilateral triangle — the standard chart whenever three parts sum to a whole. Each point's three values are barycentric weights normalized internally (`a+b+c` need not equal 1 or 100, only their ratio matters), converted to Cartesian coordinates and rendered with a full gridline mesh (three families of lines at 20/40/60/80%, one parallel to each triangle side). Reuses the exact same `x_values`/`y_values`/`z_values` and `x_label`/`y_label`/`z_label` inputs already used by 3D scatter charts — no new parameter shape introduced.

## Variants

<div data-sp-registry-table="variants" data-family="scatterternary"></div>

## Data

`x_values` (`list[float]`) — First component (A, top vertex). `y_values` (`list[float]`) — Second component (B, right vertex). `z_values` (`list[float]`) — Third component (C, left vertex). `x_label` (`str`) — Label for the top vertex. `y_label` (`str`) — Label for the right vertex. `z_label` (`str`) — Label for the left vertex. `color_values` (`list[float]`) — Marker sizes for the `"bubble"` variant. `a_min` / `b_min` / `c_min` (`float`) — Axis minimums: the triangle zooms onto the sub-region where each component is at least that fraction (their sum must stay below 0.95). Every edge carries percent tick labels that follow those minimums.

## Parameters

<div data-sp-registry-table="options" data-family="scatterternary"></div>

## Themes

<div data-sp-registry-table="themes" data-family="scatterternary"></div>

## Returns

`Chart` — object with `.html` property and `.show()` method.

<div class="sp-panel-source">
<h2>Parameters</h2>

<div data-sp-registry-table="variants" data-family="scatterternary"></div>
</div>

<div class="sp-cls sp-open" id="scatterternary-en">
<div class="sp-cls-rail">
<button class="sp-cls-toggle" onclick="spClsTog('scatterternary-en')" title="Collapse / expand">⇆</button>
<button class="sp-cls-tab sp-cact" onclick="spCls('scatterternary-en','basic',this)"><span class="sp-cic">▲</span><span class="sp-clb">Basic</span></button>
<button class="sp-cls-tab" onclick="spCls('scatterternary-en','bubble',this)"><span class="sp-cic">●</span><span class="sp-clb">Bubble</span></button>
<button class="sp-cls-tab" onclick="spCls('scatterternary-en','labeled',this)"><span class="sp-cic">●</span><span class="sp-clb">Labeled</span></button>
<button class="sp-cls-tab" onclick="spCls('scatterternary-en','lines',this)"><span class="sp-cic">〰</span><span class="sp-clb">Lines</span></button>
<button class="sp-cls-tab" onclick="spCls('scatterternary-en','filled',this)"><span class="sp-cic">◆</span><span class="sp-clb">Filled</span></button>
<button class="sp-cls-tab" onclick="spCls('scatterternary-en','contour',this)"><span class="sp-cic">◎</span><span class="sp-clb">Contour</span></button>
</div>
<div class="sp-cls-body">
<div class="sp-variant sp-von" id="scatterternary-en-basic">
<p>Single palette color, semi-transparent markers.</p>
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"basic"</code></span><span><strong>Aliases</strong> <code>basic / default / classic / dots</code></span></div>
<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-basic.html"></iframe>
</div>
<div class="sp-variant" id="scatterternary-en-bubble">
<p>Point radius scales with `color_values` (4.5× range between smallest and largest) instead of a fixed `point_size` — a fourth variable encoded as size on top of the three ternary axes.</p>
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"bubble"</code></span><span><strong>Aliases</strong> <code>bubble / sized / weighted / proportional</code></span></div>
<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-bubble.html"></iframe>
</div>
<div class="sp-variant" id="scatterternary-en-labeled">
<p>Same layout as basic, with each point's label printed beside it — useful once you need to identify specific observations, not just see the overall distribution.</p>
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"labeled"</code></span><span><strong>Aliases</strong> <code>labeled / labelled / annotated / named</code></span></div>
<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-labeled.html"></iframe>
</div>
<div class="sp-variant" id="scatterternary-en-lines">
<p>Points joined in input order by a polyline with hollow markers — a trajectory through composition space, such as a reaction path or a mixture drifting over time.</p>
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"lines"</code></span><span><strong>Aliases</strong> <code>lines / line / path / trajectory</code></span></div>
<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-lines.html"></iframe>
</div>
<div class="sp-variant" id="scatterternary-en-filled">
<p>Points closed into a translucent polygon — the outline of a compositional region such as a soil texture class or an alloy phase field.</p>
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"filled"</code></span><span><strong>Aliases</strong> <code>filled / fill / area / region</code></span></div>
<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-filled.html"></iframe>
</div>
<div class="sp-variant" id="scatterternary-en-contour">
<p>Kernel density of the points drawn as smooth filled bands with marching-triangle isolines. <code>bins</code> sets the number of levels (6), <code>bandwidth</code> the smoothing as a fraction of the triangle side (0.08), <code>colorscale</code> the palette.</p>
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"contour"</code></span><span><strong>Aliases</strong> <code>contour / density / kde / isolines</code></span></div>
<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-contour.html"></iframe>
</div>
</div>
</div>

</div>

<div class="lang-fr" style="display:none">

## Signature

`sp.scatterternary(title, x_values, y_values, z_values, *, variant="basic", x_label="A", y_label="B", z_label="C", **kwargs) -> Chart`

Alias : `sp.scatterternary`, `sp.scatter_ternary`, `sp.ternary`, `sp.ternary_plot`, `sp.ternary_scatter`, `sp.build_scatter_ternary`

## Description

`sp.scatterternary()` trace des compositions à trois composantes (ex : sable/limon/argile d'un sol, fractions d'éléments d'un alliage, parts de sondage) à l'intérieur d'un triangle équilatéral — le graphique de référence dès que trois parts forment un tout. Les trois valeurs de chaque point sont des poids barycentriques normalisés en interne (`a+b+c` n'a pas besoin de valoir 1 ou 100, seul leur ratio compte), converties en coordonnées cartésiennes et rendues avec une grille complète (trois familles de lignes à 20/40/60/80%, une parallèle à chaque côté du triangle). Réutilise exactement les mêmes entrées `x_values`/`y_values`/`z_values` et `x_label`/`y_label`/`z_label` déjà utilisées par les nuages de points 3D — aucune nouvelle forme de paramètre introduite.

## Variantes

<div data-sp-registry-table="variants" data-family="scatterternary"></div>

## Données

`x_values` (`list[float]`) — Première composante (A, sommet haut). `y_values` (`list[float]`) — Deuxième composante (B, sommet droit). `z_values` (`list[float]`) — Troisième composante (C, sommet gauche). `x_label` (`str`) — Libellé du sommet haut. `y_label` (`str`) — Libellé du sommet droit. `z_label` (`str`) — Libellé du sommet gauche. `color_values` (`list[float]`) — Tailles des marqueurs pour la variante `"bubble"`. `a_min` / `b_min` / `c_min` (`float`) — Minimums d'axes : le triangle zoome sur la sous-région où chaque composante vaut au moins cette fraction (leur somme doit rester sous 0,95). Chaque arête porte des graduations en pourcentage qui suivent ces minimums.

## Paramètres

<div data-sp-registry-table="options" data-family="scatterternary"></div>

## Thèmes

<div data-sp-registry-table="themes" data-family="scatterternary"></div>

## Retour

`Chart` — objet avec une propriété `.html` et une méthode `.show()`.

<div class="sp-panel-source">
<h2>Paramètres</h2>

<div data-sp-registry-table="variants" data-family="scatterternary"></div>
</div>

<div class="sp-cls sp-open" id="scatterternary-fr">
<div class="sp-cls-rail">
<button class="sp-cls-toggle" onclick="spClsTog('scatterternary-fr')" title="Collapse / expand">⇆</button>
<button class="sp-cls-tab sp-cact" onclick="spCls('scatterternary-fr','basic',this)"><span class="sp-cic">▲</span><span class="sp-clb">Basic</span></button>
<button class="sp-cls-tab" onclick="spCls('scatterternary-fr','bubble',this)"><span class="sp-cic">●</span><span class="sp-clb">Bulle</span></button>
<button class="sp-cls-tab" onclick="spCls('scatterternary-fr','labeled',this)"><span class="sp-cic">●</span><span class="sp-clb">Labeled</span></button>
<button class="sp-cls-tab" onclick="spCls('scatterternary-fr','lines',this)"><span class="sp-cic">〰</span><span class="sp-clb">Lignes</span></button>
<button class="sp-cls-tab" onclick="spCls('scatterternary-fr','filled',this)"><span class="sp-cic">◆</span><span class="sp-clb">Rempli</span></button>
<button class="sp-cls-tab" onclick="spCls('scatterternary-fr','contour',this)"><span class="sp-cic">◎</span><span class="sp-clb">Contour</span></button>
</div>
<div class="sp-cls-body">
<div class="sp-variant sp-von" id="scatterternary-fr-basic">
<p>Couleur de palette unique, marqueurs semi-transparents.</p>
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"basic"</code></span><span><strong>Alias</strong> <code>basic / default / classic / dots</code></span></div>
<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-basic.html"></iframe>
</div>
<div class="sp-variant" id="scatterternary-fr-bubble">
<p>Le rayon des points varie selon `color_values` (facteur 4.5 entre le plus petit et le plus grand) au lieu d'un `point_size` fixe — une quatrième variable encodée en taille en plus des trois axes ternaires.</p>
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"bubble"</code></span><span><strong>Alias</strong> <code>bubble / sized / weighted / proportional</code></span></div>
<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-bubble.html"></iframe>
</div>
<div class="sp-variant" id="scatterternary-fr-labeled">
<p>Même disposition que basic, avec le label de chaque point affiché à côté — utile dès qu'il faut identifier des observations précises, pas seulement voir la distribution globale.</p>
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"labeled"</code></span><span><strong>Alias</strong> <code>labeled / labelled / annotated / named</code></span></div>
<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-labeled.html"></iframe>
</div>
<div class="sp-variant" id="scatterternary-fr-lines">
<p>Points reliés dans l'ordre d'entrée par une polyligne à marqueurs creux — une trajectoire dans l'espace des compositions, comme un chemin réactionnel ou un mélange qui dérive dans le temps.</p>
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"lines"</code></span><span><strong>Alias</strong> <code>lines / line / path / trajectory</code></span></div>
<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-lines.html"></iframe>
</div>
<div class="sp-variant" id="scatterternary-fr-filled">
<p>Points fermés en un polygone translucide — le contour d'une région de composition, comme une classe de texture de sol ou un domaine de phase d'alliage.</p>
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"filled"</code></span><span><strong>Alias</strong> <code>filled / fill / area / region</code></span></div>
<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-filled.html"></iframe>
</div>
<div class="sp-variant" id="scatterternary-fr-contour">
<p>Densité à noyau des points tracée en bandes pleines lissées avec isolignes par marching triangles. <code>bins</code> fixe le nombre de niveaux (6), <code>bandwidth</code> le lissage en fraction du côté du triangle (0,08), <code>colorscale</code> la palette.</p>
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"contour"</code></span><span><strong>Alias</strong> <code>contour / density / kde / isolines</code></span></div>
<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/scatterternary-contour.html"></iframe>
</div>
</div>
</div>

</div>
