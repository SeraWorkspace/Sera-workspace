# ROC and Classifier Evaluation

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

`sp.roc(title, *, y_true, y_score, variant="roc", pos_label=1, series_names=None, bins=10, **kwargs) -> Chart`

Aliases: `sp.roc`, `sp.roc_chart`, `sp.roc_plot`, `sp.classifier_curve`, `sp.classifier_evaluation`

## Description

`sp.roc()` judges a classifier from the true classes and the scores it gave. The same data feeds every variant: how well it ranks, how precise it is, whether its probabilities are right, which threshold to choose, and how many positives its best scores capture. Give one list of scores per model to compare several on the same chart.

```python
import seraplot as sp

truth = [0, 0, 1, 1, 0, 1]
forest = [0.10, 0.40, 0.35, 0.80, 0.20, 0.90]
linear = [0.30, 0.50, 0.45, 0.60, 0.40, 0.70]

sp.roc(
    "Churn model",
    y_true=truth,
    y_score=[forest, linear],
    series_names=["Forest", "Linear"],
)
```

## Data

`y_true` (`list`): the true class of each case, as 0 and 1, booleans or texts. `y_score` (`list[float]` or `list[list[float]]`): the score of each case, or one list per model. `pos_label`: the class counted as positive, `1` by default. It is needed when the classes are texts. `series_names` (`list[str]`): the model names. `bins` (`int`): the number of bins of the calibration variant.

Rows with a missing class or score are left out. Tied scores count as a single threshold.

## Variants

<div data-sp-registry-table="variants" data-family="roc"></div>

## Parameters

<div data-sp-registry-table="options" data-family="roc"></div>

## Returns

`Chart`: object with `.html` property and `.show()` method.

<div class="sp-cls sp-open" id="roc-en">
<div class="sp-cls-rail">
<button class="sp-cls-toggle" onclick="spClsTog('roc-en')" title="Collapse / expand">⇆</button>
<button class="sp-cls-tab sp-cact" onclick="spCls('roc-en','roc',this)"><span class="sp-cic">R</span><span class="sp-clb">ROC</span></button>
<button class="sp-cls-tab" onclick="spCls('roc-en','precision_recall',this)"><span class="sp-cic">P</span><span class="sp-clb">Precision-recall</span></button>
<button class="sp-cls-tab" onclick="spCls('roc-en','calibration',this)"><span class="sp-cic">C</span><span class="sp-clb">Calibration</span></button>
<button class="sp-cls-tab" onclick="spCls('roc-en','threshold',this)"><span class="sp-cic">T</span><span class="sp-clb">Threshold</span></button>
<button class="sp-cls-tab" onclick="spCls('roc-en','gain',this)"><span class="sp-cic">G</span><span class="sp-clb">Cumulative gain</span></button>
</div>
<div class="sp-cls-body">
<div class="sp-variant sp-von" id="roc-en-roc">
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"roc"</code></span><span><strong>Aliases</strong> <code>roc / basic / default / auc</code></span><span><strong>Returns</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">True positive rate against false positive rate. The legend gives the area under the curve and a marker shows the cut that best separates the two classes (Youden's index).</p>

<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/roc-roc.html"></iframe>
</div>
<div class="sp-variant" id="roc-en-precision_recall">
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"precision_recall"</code></span><span><strong>Aliases</strong> <code>precision_recall / pr / pr_curve / average_precision</code></span><span><strong>Returns</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Precision against recall, drawn as steps. The legend gives the average precision. Dashed lines show chance level and the curves of equal F1. Prefer it to the ROC curve when positives are rare.</p>

<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/roc-precision_recall.html"></iframe>
</div>
<div class="sp-variant" id="roc-en-calibration">
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"calibration"</code></span><span><strong>Aliases</strong> <code>calibration / reliability / calibration_curve / brier</code></span><span><strong>Returns</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Observed rate against predicted probability, per bin, with 95% Wilson intervals. The bars below show how many cases each bin holds. The legend gives the Brier score, lower is better. Scores must be probabilities between 0 and 1.</p>

<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/roc-calibration.html"></iframe>
</div>
<div class="sp-variant" id="roc-en-threshold">
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"threshold"</code></span><span><strong>Aliases</strong> <code>threshold / thresholds / cutoff / f1</code></span><span><strong>Returns</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Precision, recall and F1 for each possible threshold, with the best F1 marked. With several models, one F1 curve per model.</p>

<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/roc-threshold.html"></iframe>
</div>
<div class="sp-variant" id="roc-en-gain">
<div class="sp-vmeta"><span><strong>Variant</strong> <code>"gain"</code></span><span><strong>Aliases</strong> <code>gain / cumulative_gain / gains / capture</code></span><span><strong>Returns</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Share of positives found when only the best-scored cases are examined. The upper dashed line is a perfect ranking.</p>

<div class="sp-preview-label">Preview</div>
<iframe class="sp-preview-frame" data-src="../../previews/roc-gain.html"></iframe>
</div>
</div>
</div>

</div>

<div class="lang-fr">

<h2>Signature</h2>

`sp.roc(title, *, y_true, y_score, variant="roc", pos_label=1, series_names=None, bins=10, **kwargs) -> Chart`

Alias : `sp.roc`, `sp.roc_chart`, `sp.roc_plot`, `sp.classifier_curve`, `sp.classifier_evaluation`

<h2>Description</h2>

`sp.roc()` évalue un classifieur à partir des vraies classes et des scores qu'il a donnés. Les mêmes données servent à toutes les variantes : la qualité du classement, la précision, la justesse des probabilités, le seuil à choisir et la part des positifs captée par les meilleurs scores. Donnez une liste de scores par modèle pour en comparer plusieurs sur le même graphique.

```python
import seraplot as sp

truth = [0, 0, 1, 1, 0, 1]
forest = [0.10, 0.40, 0.35, 0.80, 0.20, 0.90]
linear = [0.30, 0.50, 0.45, 0.60, 0.40, 0.70]

sp.roc(
    "Modèle d'attrition",
    y_true=truth,
    y_score=[forest, linear],
    series_names=["Forest", "Linear"],
)
```

<h2>Données</h2>

`y_true` (`list`) : la vraie classe de chaque cas, en 0 et 1, booléens ou textes. `y_score` (`list[float]` ou `list[list[float]]`) : le score de chaque cas, ou une liste par modèle. `pos_label` : la classe considérée comme positive, `1` par défaut. Elle est nécessaire quand les classes sont des textes. `series_names` (`list[str]`) : les noms des modèles. `bins` (`int`) : le nombre de tranches de la variante calibration.

Les lignes sans classe ou sans score sont écartées. Les scores égaux comptent comme un seul seuil.

<h2>Variantes</h2>

<div data-sp-registry-table="variants" data-family="roc"></div>

<h2>Paramètres</h2>

<div data-sp-registry-table="options" data-family="roc"></div>

<h2>Retour</h2>

`Chart` : objet avec propriété `.html` et méthode `.show()`.

<div class="sp-cls sp-open" id="roc-fr">
<div class="sp-cls-rail">
<button class="sp-cls-toggle" onclick="spClsTog('roc-fr')" title="Réduire / déplier">⇆</button>
<button class="sp-cls-tab sp-cact" onclick="spCls('roc-fr','roc',this)"><span class="sp-cic">R</span><span class="sp-clb">ROC</span></button>
<button class="sp-cls-tab" onclick="spCls('roc-fr','precision_recall',this)"><span class="sp-cic">P</span><span class="sp-clb">Précision-rappel</span></button>
<button class="sp-cls-tab" onclick="spCls('roc-fr','calibration',this)"><span class="sp-cic">C</span><span class="sp-clb">Calibration</span></button>
<button class="sp-cls-tab" onclick="spCls('roc-fr','threshold',this)"><span class="sp-cic">T</span><span class="sp-clb">Seuil</span></button>
<button class="sp-cls-tab" onclick="spCls('roc-fr','gain',this)"><span class="sp-cic">G</span><span class="sp-clb">Gain cumulé</span></button>
</div>
<div class="sp-cls-body">
<div class="sp-variant sp-von" id="roc-fr-roc">
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"roc"</code></span><span><strong>Alias</strong> <code>roc / basic / default / auc</code></span><span><strong>Retour</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Taux de vrais positifs selon le taux de faux positifs. La légende donne l'aire sous la courbe et un repère montre le seuil qui sépare le mieux les deux classes (indice de Youden).</p>

<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/roc-roc.html"></iframe>
</div>
<div class="sp-variant" id="roc-fr-precision_recall">
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"precision_recall"</code></span><span><strong>Alias</strong> <code>precision_recall / pr / pr_curve / average_precision</code></span><span><strong>Retour</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Précision selon le rappel, tracée en escalier. La légende donne la précision moyenne. Les pointillés montrent le niveau du hasard et les courbes de même F1. À préférer à la courbe ROC quand les positifs sont rares.</p>

<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/roc-precision_recall.html"></iframe>
</div>
<div class="sp-variant" id="roc-fr-calibration">
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"calibration"</code></span><span><strong>Alias</strong> <code>calibration / reliability / calibration_curve / brier</code></span><span><strong>Retour</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Taux observé selon la probabilité prédite, par tranche, avec intervalles de Wilson à 95 %. Les barres du bas montrent le nombre de cas par tranche. La légende donne le score de Brier, plus bas est meilleur. Les scores doivent être des probabilités entre 0 et 1.</p>

<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/roc-calibration.html"></iframe>
</div>
<div class="sp-variant" id="roc-fr-threshold">
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"threshold"</code></span><span><strong>Alias</strong> <code>threshold / thresholds / cutoff / f1</code></span><span><strong>Retour</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Précision, rappel et F1 pour chaque seuil possible, avec le meilleur F1 repéré. Avec plusieurs modèles, une courbe F1 par modèle.</p>

<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/roc-threshold.html"></iframe>
</div>
<div class="sp-variant" id="roc-fr-gain">
<div class="sp-vmeta"><span><strong>Variante</strong> <code>"gain"</code></span><span><strong>Alias</strong> <code>gain / cumulative_gain / gains / capture</code></span><span><strong>Retour</strong> <code>Chart</code></span></div>
<p style="color:#94a3b8;font-size:13px;margin:0 0 14px">Part des positifs trouvés quand on n'examine que les cas les mieux notés. Le pointillé du haut est un classement parfait.</p>

<div class="sp-preview-label">Aperçu</div>
<iframe class="sp-preview-frame" data-src="../../previews/roc-gain.html"></iframe>
</div>
</div>
</div>

</div>
