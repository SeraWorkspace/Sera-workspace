# Forest Plot

<div class="lang-en">

<style>
.sp-preview-frame{width:100%;height:480px;border:none;border-radius:10px;display:block;background:#0d1117;margin-top:10px;box-shadow:0 8px 24px -8px rgba(0,0,0,.5)}
</style>
<script>
function spTab(g,id,btn){var r=document.getElementById(g);r.querySelectorAll('.sp-tc').forEach(function(e){e.classList.remove('sp-on')});r.querySelectorAll('.sp-tb').forEach(function(b){b.classList.remove('sp-act')});document.getElementById(id).classList.add('sp-on');btn.classList.add('sp-act');if(window.hljs)document.getElementById(id).querySelectorAll('code').forEach(function(c){try{(hljs.highlightElement||hljs.highlightBlock).call(hljs,c)}catch(e){}})}
function spCls(scope,name,btn){var root=document.getElementById(scope);root.querySelectorAll('.sp-variant').forEach(function(s){s.classList.remove('sp-von')});root.querySelectorAll('.sp-cls-tab').forEach(function(b){b.classList.remove('sp-cact')});document.getElementById(scope+'-'+name).classList.add('sp-von');btn.classList.add('sp-cact');if(window.hljs)document.getElementById(scope+'-'+name).querySelectorAll('code').forEach(function(c){try{(hljs.highlightElement||hljs.highlightBlock).call(hljs,c)}catch(e){}})}
function spClsTog(id){document.getElementById(id).classList.toggle('sp-open')}
document.addEventListener('DOMContentLoaded',function(){if(window.hljs)document.querySelectorAll('.sp-tc.sp-on code').forEach(function(c){try{(hljs.highlightElement||hljs.highlightBlock).call(hljs,c)}catch(e){}})});
</script>

## Signature

`sp.forest(title, labels, values, *, error_low=None, error_high=None, variant="basic", categories=None, pooling="both", log_scale=False, reference=None, confidence=0.95, **kwargs) -> Chart`

Aliases: `sp.forest`, `sp.forest_plot`, `sp.forest_chart`, `sp.dot_whisker`

## Description

`sp.forest()` compares estimates and their uncertainty, one row each. Use it for the studies of a meta-analysis, the coefficients of a regression or the results of several A/B tests. The values are also written on the right of the chart.

```python
import seraplot as sp

sp.forest(
    "Treatment against control",
    labels=["Trial A", "Trial B", "Trial C"],
    values=[0.72, 0.85, 0.64],
    error_low=[0.18, 0.14, 0.21],
    error_high=[0.24, 0.17, 0.31],
    log_scale=True,
    x_label="Odds ratio",
    variant="summary",
)
```

## Data

`values` (`list[float]`): the estimates. `error_low` and `error_high` (`list[float]`): distance from the estimate to each end of its interval. With only one of them, the interval is symmetric. `categories` (`list[str]`): the group of each row, for the subgroup variant.

Set `log_scale=True` for ratios (odds, risk, hazard): the axis is logarithmic, no effect is 1 and the pooling is done on logarithms. `reference` moves the line of no effect. `confidence` is the level of the intervals you give, `0.95` by default: the standard errors are deduced from it. `left_label` and `right_label` name the two sides of the line.

A row without an estimate is shown as not estimable. A row without an interval is drawn but not pooled. Beyond 120 rows, the most precise ones are drawn and all of them are pooled.

## Variants

<div data-sp-registry-table="variants" data-family="forest"></div>

## Parameters

<div data-sp-registry-table="options" data-family="forest"></div>

## Returns

`Chart`: object with `.html` property and `.show()` method.

<div class="sp-cls sp-open" id="forest-en">
<div class="sp-cls-rail">
<button class="sp-cls-toggle" onclick="spClsTog('forest-en')" title="Collapse / expand">⇆</button>
<button class="sp-cls-tab sp-cact" onclick="spCls('forest-en','basic',this)"><span class="sp-cic">B</span><span class="sp-clb">Basic</span></button>
<button class="sp-cls-tab" onclick="spCls('forest-en','summary',this)"><span class="sp-cic">S</span><span class="sp-clb">Summary</span></button>
<button class="sp-cls-tab" onclick="spCls('forest-en','subgroup',this)"><span class="sp-cic">G</span><span class="sp-clb">Subgroup</span></button>
</div>
<div class="sp-cls-body">
<div class="sp-variant sp-von" id="forest-en-basic">
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"basic"</code></span><span><strong>Aliases</strong> <code>basic / default / estimates / coefficients</code></span><span><strong>Returns</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">One row per study, model or variable: the estimate, its interval and a square whose size follows its precision. The dashed line marks no effect.</p>

<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/forest-basic.html"></iframe>
</div>
<div class="sp-variant" id="forest-en-summary">
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"summary"</code></span><span><strong>Aliases</strong> <code>summary / pooled / meta / meta_analysis</code></span><span><strong>Returns</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Adds the pooled effect as a diamond, with a fixed effect (inverse variance) and random effects (DerSimonian-Laird), then Q, I² and tau². <code>pooling</code> keeps one of them.</p>

<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/forest-summary.html"></iframe>
</div>
<div class="sp-variant" id="forest-en-subgroup">
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"subgroup"</code></span><span><strong>Aliases</strong> <code>subgroup / subgroups / grouped / by_group</code></span><span><strong>Returns</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Pools each group of <code>categories</code> and all studies together, and tests whether the groups differ.</p>

<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/forest-subgroup.html"></iframe>
</div>
</div>
</div>

</div>

<div class="lang-fr">

<h2>Signature</h2>

`sp.forest(title, labels, values, *, error_low=None, error_high=None, variant="basic", categories=None, pooling="both", log_scale=False, reference=None, confidence=0.95, **kwargs) -> Chart`

Alias : `sp.forest`, `sp.forest_plot`, `sp.forest_chart`, `sp.dot_whisker`

<h2>Description</h2>

`sp.forest()` compare des estimations et leur incertitude, une par ligne. Il convient aux études d'une méta-analyse, aux coefficients d'une régression ou aux résultats de plusieurs tests A/B. Les valeurs sont aussi écrites à droite du graphique.

```python
import seraplot as sp

sp.forest(
    "Traitement contre témoin",
    labels=["Trial A", "Trial B", "Trial C"],
    values=[0.72, 0.85, 0.64],
    error_low=[0.18, 0.14, 0.21],
    error_high=[0.24, 0.17, 0.31],
    log_scale=True,
    x_label="Rapport de cotes",
    variant="summary",
)
```

<h2>Données</h2>

`values` (`list[float]`) : les estimations. `error_low` et `error_high` (`list[float]`) : la distance entre l'estimation et chaque bout de son intervalle. Avec un seul des deux, l'intervalle est symétrique. `categories` (`list[str]`) : le groupe de chaque ligne, pour la variante par sous-groupes.

Mettez `log_scale=True` pour des rapports (cotes, risques, hasards) : l'axe est logarithmique, l'absence d'effet vaut 1 et la synthèse se fait sur les logarithmes. `reference` déplace la ligne d'absence d'effet. `confidence` est le niveau des intervalles donnés, `0.95` par défaut : les erreurs types en sont déduites. `left_label` et `right_label` nomment les deux côtés de la ligne.

Une ligne sans estimation est indiquée comme non estimable. Une ligne sans intervalle est tracée mais ne compte pas dans la synthèse. Au-delà de 120 lignes, les plus précises sont tracées et toutes comptent dans la synthèse.

<h2>Variantes</h2>

<div data-sp-registry-table="variants" data-family="forest"></div>

<h2>Paramètres</h2>

<div data-sp-registry-table="options" data-family="forest"></div>

<h2>Retour</h2>

`Chart` : objet avec propriété `.html` et méthode `.show()`.

<div class="sp-cls sp-open" id="forest-fr">
<div class="sp-cls-rail">
<button class="sp-cls-toggle" onclick="spClsTog('forest-fr')" title="Réduire / déplier">⇆</button>
<button class="sp-cls-tab sp-cact" onclick="spCls('forest-fr','basic',this)"><span class="sp-cic">B</span><span class="sp-clb">Simple</span></button>
<button class="sp-cls-tab" onclick="spCls('forest-fr','summary',this)"><span class="sp-cic">S</span><span class="sp-clb">Synthèse</span></button>
<button class="sp-cls-tab" onclick="spCls('forest-fr','subgroup',this)"><span class="sp-cic">G</span><span class="sp-clb">Sous-groupes</span></button>
</div>
<div class="sp-cls-body">
<div class="sp-variant sp-von" id="forest-fr-basic">
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"basic"</code></span><span><strong>Alias</strong> <code>basic / default / estimates / coefficients</code></span><span><strong>Retour</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Une ligne par étude, modèle ou variable : l'estimation, son intervalle et un carré dont la taille suit la précision. Le pointillé marque l'absence d'effet.</p>

<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/forest-basic.html"></iframe>
</div>
<div class="sp-variant" id="forest-fr-summary">
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"summary"</code></span><span><strong>Alias</strong> <code>summary / pooled / meta / meta_analysis</code></span><span><strong>Retour</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Ajoute l'effet global en losange, en effet fixe (inverse de la variance) et en effets aléatoires (DerSimonian-Laird), puis Q, I² et tau². <code>pooling</code> n'en garde qu'un.</p>

<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/forest-summary.html"></iframe>
</div>
<div class="sp-variant" id="forest-fr-subgroup">
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"subgroup"</code></span><span><strong>Alias</strong> <code>subgroup / subgroups / grouped / by_group</code></span><span><strong>Retour</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Regroupe chaque groupe de <code>categories</code> puis toutes les études, et teste si les groupes diffèrent.</p>

<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/forest-subgroup.html"></iframe>
</div>
</div>
</div>

</div>
