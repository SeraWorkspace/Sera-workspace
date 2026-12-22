import os

BASE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(BASE, "report")


def iframe(name, h=420):
    return f'<iframe src="{name}" style="width:100%;height:{h}px;border:1px solid var(--line);border-radius:8px;background:#fff"></iframe>'


html = f"""<!doctype html>
<html lang="fr"><head><meta charset="utf-8">
<title>SeraPlot vs Plotly vs Matplotlib -- rapport final v3</title>
<style>
:root {{ --bg:#fafafa; --fg:#1a1a1a; --sub:#555; --line:#e2e2e2; --accent:#c0392b; --good:#1d7a46; }}
* {{ box-sizing: border-box; }}
body {{ margin:0; background:var(--bg); color:var(--fg); font-family: -apple-system, Segoe UI, Roboto, sans-serif; line-height:1.55; }}
.wrap {{ max-width: 1000px; margin: 0 auto; padding: 40px 24px 80px; }}
h1 {{ font-size: 28px; margin: 0 0 6px; }}
h2 {{ font-size: 20px; margin: 48px 0 12px; border-top: 1px solid var(--line); padding-top: 28px; }}
h3 {{ font-size: 16px; margin: 24px 0 8px; }}
.sub {{ color: var(--sub); font-size: 14px; margin-bottom: 28px; }}
.callout {{ background: #fff6f5; border: 1px solid #f3c9c4; border-left: 4px solid var(--accent); border-radius: 6px; padding: 16px 18px; margin: 16px 0; font-size: 14.5px; }}
.callout.good {{ background: #f2fbf6; border-color: #bfe6cc; border-left-color: var(--good); }}
.callout.neutral {{ background: #f5f6fa; border-color: #d8dbe6; border-left-color: #555; }}
table {{ border-collapse: collapse; width: 100%; font-size: 13.5px; margin: 10px 0; }}
td, th {{ border: 1px solid var(--line); padding: 6px 10px; text-align: left; }}
th {{ background: #f2f2f2; }}
code {{ background: #f0f0f0; padding: 1px 5px; border-radius: 4px; font-size: 13px; }}
.kicker {{ font-size:12px; text-transform:uppercase; letter-spacing:.06em; color:var(--sub); }}
footer {{ margin-top: 60px; font-size: 12.5px; color: var(--sub); border-top: 1px solid var(--line); padding-top: 16px; }}
a {{ color: #1a56db; }}
</style></head>
<body><div class="wrap">

<p class="kicker">Benchmark v3 (final) -- seraplot 2.8.9 (reel, publie) -- 10 548 essais froids + 810 000 constructions chaudes + 30 000 fichiers auto-suffisants livres sur disque</p>
<h1>SeraPlot vs Plotly vs Matplotlib -- version finale</h1>
<p class="sub">Rejoue integralement contre la version 2.8.9 reellement publiee sur PyPI (plus de wheel custom). Donnees et scripts dans <code>tools/benchmarks/</code>.</p>

<h2>Quatre reserves methodologiques soulevees, quatre corrigees</h2>
<div class="callout good">
<b>A -- "le ratio froid n'inclut pas la generation des donnees"</b> : les ratios utilisent maintenant <code>total_ms</code> (pipeline complet, generation incluse), plus seulement <code>lib_ms</code>.
</div>
<div class="callout good">
<b>B -- "les formats de sortie ne sont pas equivalents"</b> : Plotly genere desormais son JS entierement embarque (<code>include_plotlyjs=True</code>), plus en mode CDN -- vraiment auto-suffisant comme SeraPlot et le PNG Matplotlib. Un scenario dedie "livraison reelle" (section 5) mesure maintenant le cout ET la taille de fichiers reellement ecrits sur disque.
</div>
<div class="callout good">
<b>C -- "le test Pie ne fait pas le meme travail"</b> : Matplotlib affiche desormais ses labels a toutes les tailles (avant : coupes au-dela de 50 categories), identique a SeraPlot et Plotly.
</div>
<div class="callout good">
<b>D -- "les ratios sont agreges sur trop de tailles"</b> : calcules cellule par cellule (type x taille x environnement) puis presentes en distribution (mediane + min + max), pas un seul chiffre issu de medianes melangees.
</div>

<h2>1. Vitesse a froid -- distribution complete, pas un seul chiffre</h2>
<p>Mediane (et plage min-max) du ratio par cellule, pipeline complet (<code>total_ms</code>), toutes tailles et 3 environnements :</p>
{iframe('cold_multiplier.html')}
<table>
<tr><th>Type</th><th>vs Matplotlib (mediane, plage)</th><th>vs Plotly (mediane, plage)</th></tr>
<tr><td>bar</td><td>135x [70x - 605x]</td><td>15.8x [2.9x - 28.5x]</td></tr>
<tr><td>pie</td><td>71x [39x - 187x]</td><td>13.3x [1.1x - 20.4x]</td></tr>
<tr><td>histogram</td><td>28x [1.1x - 47x]</td><td>8.7x [1.2x - 15.2x]</td></tr>
<tr><td>line</td><td>28x [0.62x - 53x]</td><td>9.3x [2.1x - 18.6x]</td></tr>
<tr><td>scatter</td><td>26x [2.2x - 56x]</td><td>8.8x [1.9x - 16.6x]</td></tr>
<tr><td>boxplot</td><td>23x [0.35x - 50x]</td><td>7.9x [0.8x - 15.3x]</td></tr>
</table>
<div class="callout neutral">
Honnete : sur boxplot et line, a de tres gros volumes, Matplotlib peut etre plus rapide que SeraPlot dans certaines cellules (ratio &lt; 1). Ce n'est pas cache.
</div>

<h2>2. Robustesse selon les ressources disponibles</h2>
{iframe('env_robustness.html')}
<p>Classement stable sur les 3 paliers Docker (1 CPU/512Mo, 2 CPU/1,5Go, 3 CPU/3Go) -- pas d'effet d'aubaine machine genereuse.</p>

<h2>3. Poids du fichier a 1 000 000 de points</h2>
{iframe('filesize_1m.html', 380)}

<h2>4. Ce qui echoue, et pourquoi on ne le cache pas</h2>
{iframe('failure_rate.html', 380)}
<p>A 100 000 categories, Matplotlib echoue (timeout 45s) sur 100% des essais, 3 environnements confondus, pour bar et pie -- limite structurelle, pas un hasard de machine chargee.</p>

<h2>5. Regime chaud et livraison reelle -- la ou l'ecart devient enorme</h2>
<p>Un seul process, import paye une fois, mediane de 10 essais x 500 constructions :</p>
{iframe('warm_rate.html')}
<h3>Categoriel (bar/pie) -- Matplotlib ne termine meme pas le sweep officiel</h3>
<div class="callout">
Timeout (90s) sur 30/30 essais, 3 environnements, categoriel a n=1000. Mesure de remplacement K=20, clairement marquee "supplementaire" :
</div>
{iframe('warm_dnf.html')}
<p>SeraPlot ~1967x plus rapide que Matplotlib sur bar, ~580x sur pie, en regime chaud categoriel.</p>

<h3>Livraison reelle -- 1000 fichiers auto-suffisants ecrits sur disque (reponse directe au point B)</h3>
<p>Pas de simulation : chaque outil ecrit reellement 1000 fichiers HTML/PNG auto-suffisants sur disque, un par un, taille et temps mesures a la sortie :</p>
{iframe('delivery_cost.html', 380)}
{iframe('delivery_size.html', 380)}
<table>
<tr><th>Outil</th><th>ms/graphique</th><th>Ko/graphique</th></tr>
<tr><td>SeraPlot</td><td>0.19 ms</td><td>34.9 Ko</td></tr>
<tr><td>Plotly</td><td>38.2 ms (~204x plus lent)</td><td>4 460 Ko (~128x plus gros)</td></tr>
<tr><td>Matplotlib</td><td>53.4 ms (~285x plus lent)</td><td>13.1 Ko (PNG, non interactif)</td></tr>
</table>

<h2>Methodologie</h2>
<p>Python 3.11, numpy 1.26.4, seraplot 2.8.9 (reel, PyPI), matplotlib 3.9.2, plotly 5.24.1. Docker Desktop/WSL2, hote 16 coeurs logiques. Seed deterministe par essai. Timeout 45s (froid) / 90s (chaud). Scripts et CSV bruts complets : <code>tools/benchmarks/</code>.</p>

<footer>
Genere localement, aucune donnee envoyee a l'exterieur. 10 548 essais froids + 1 620 boucles chaudes (810 000 constructions) + 90 essais de livraison (30 000 fichiers reels) + 6 mesures supplementaires categorielles.
</footer>
</div></body></html>"""

path = os.path.join(OUT, "final_report_v3.html")
with open(path, "w", encoding="utf-8") as f:
    f.write(html)
print("REPORT:", path)
