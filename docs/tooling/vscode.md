# VS Code Extension

<div id="sp-pip-wrap">
  <img id="sp-pip-img" src="https://raw.githubusercontent.com/feur25/seraplot-documentation/main/seraplot-demo.gif" alt="SeraPlot Live Preview" decoding="async">
</div>

<div id="sp-pip-float">
  <img src="https://raw.githubusercontent.com/feur25/seraplot-documentation/main/seraplot-demo.gif" alt="" decoding="async">
  <div class="sp-pip-bar">
    <span class="sp-pip-lbl">Live Preview</span>
    <button class="sp-pip-x" id="sp-pip-close" title="Close">×</button>
  </div>
</div>

<div class="lang-en">

Official **SeraPlot** extension for Visual Studio Code — live preview for Python, JavaScript, TypeScript and C#, a chart studio, a theme studio, a gallery, snippets and a WebAssembly playground.

**Marketplace**: <https://marketplace.visualstudio.com/items?itemName=feur25.seraplot-vscode>

---

## Install

<div class="sp-isw">
<div class="sp-isw-hdr">
<button class="sp-isw-tab on" onclick="spIsw('en','mp',this)">🛒 Marketplace</button>
<button class="sp-isw-tab" onclick="spIsw('en','vsix',this)">📦 .vsix file</button>
</div>
<div class="sp-isw-body">

<div id="sp-isw-en-mp" class="sp-isw-pane on">
<p class="sp-isw-desc">From the command palette or terminal — no browser needed:</p>
<pre><code>ext install feur25.seraplot-vscode</code></pre>
<p class="sp-isw-desc" style="margin-top:12px">Or from the Extensions view <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>X</kbd>, search <strong>SeraPlot</strong>:</p>
<a class="sp-mkt-btn" href="https://marketplace.visualstudio.com/items?itemName=feur25.seraplot-vscode" target="_blank" rel="noopener">Open in VS Code Marketplace →</a>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">💡</span>
<span>The extension auto-detects your Python environment via <code>seraplot.pythonPath</code>. Works on Windows, macOS and Linux.</span>
</div>
</div>

<div id="sp-isw-en-vsix" class="sp-isw-pane">
<p class="sp-isw-desc">Download the <code>.vsix</code> from the <a href="https://github.com/SeraWorkspace/seraplot-extention-vsce/releases/latest" target="_blank" rel="noopener">GitHub releases page</a>, then install via terminal:</p>
<pre data-release="SeraWorkspace/seraplot-extention-vsce" data-version="{{latest SeraWorkspace/seraplot-extention-vsce}}"><code class="language-bash">code --install-extension seraplot-vscode-{{latest SeraWorkspace/seraplot-extention-vsce}}.vsix</code></pre>
<p class="sp-isw-desc" style="margin-top:12px">Or drag the <code>.vsix</code> file directly into the VS Code Extensions panel.</p>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">📦</span>
<span>Ideal for air-gapped environments, corporate proxies, or pinning a specific version without going through the Marketplace.</span>
</div>
</div>

</div>
</div>

---

## Commands

Every command is in the palette (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd>) and in the **SeraPlot** activity-bar panel, with *Quick Actions*, the *Chart Gallery* and *Recent Files*.

| ID | Title | Description |
|----|-------|-------------|
| `seraplot.preview` | SeraPlot: Live Preview | Render every chart of the current Python, JavaScript, TypeScript or C# file in a side panel |
| `seraplot.refreshPreview` | SeraPlot: Refresh Preview | Force a re-render |
| `seraplot.togglePreview` | SeraPlot: Toggle Live Preview | Open or close the preview |
| `seraplot.previewMode` | SeraPlot: Switch Preview Mode | Cycle the preview between panel, tab and window |
| `seraplot.previewFloat` | SeraPlot: Float Preview to New Window | Detach the preview to its own window, e.g. on a second screen |
| `seraplot.chartStudio` | SeraPlot: Open Chart Studio | Pick a chart and variant, fill its parameters and chain methods, then insert the code |
| `seraplot.methodToggle` | SeraPlot: Method Toggle | Chain builder for chart methods, showing only those that change the selected chart |
| `seraplot.gallery` | SeraPlot: Open Gallery | Searchable cards for every chart family, with favorites and folders |
| `seraplot.themeStudio` | SeraPlot: Open Theme Studio | Visual editor for every <code>sp.config(...)</code> option, plus the extension's own colors |
| `seraplot.wasmPlayground` | SeraPlot: WASM Playground | Try charts in the bundled WebAssembly engine, no Python needed |
| `seraplot.insertChart` | SeraPlot: Insert Chart… | Quick-pick a chart and insert it at the cursor |
| `seraplot.insertConfig` | SeraPlot: Insert sp.config(…) | Insert a fully expanded config block |
| `seraplot.newDemo` | SeraPlot: New Demo File | Create a starter scratch file |
| `seraplot.exportHtml` | SeraPlot: Export Preview as HTML | Save the rendered chart as a standalone page |
| `seraplot.autoInstall` | SeraPlot: Install / Update SeraPlot | Pick Python (PyPI), Node.js (npm) or C# (NuGet), then a version |
| `seraplot.useWheel` | SeraPlot: Drop / Use Wheel (.whl) | Preview against a local SeraPlot wheel in an isolated cache |
| `seraplot.refreshCatalog` | SeraPlot: Refresh Framework Catalog | Re-read the charts and methods of the installed SeraPlot |
| `seraplot.checkInstall` | SeraPlot: Check Installation | Verify that Python and SeraPlot are reachable |
| `seraplot.sysmon` | SeraPlot: Monitor System | CPU, RAM and disk usage while rendering |
| `seraplot.keyboardShortcuts` | SeraPlot: Keyboard Shortcuts | Open VS Code's shortcut editor filtered to SeraPlot |

The **Live Preview** button also appears in the editor title bar and the status bar.

---

## Keyboard shortcuts

| Keys | Command |
|------|---------|
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>P</kbd> | Live Preview |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>R</kbd> | Refresh Preview |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Chart Studio |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>G</kbd> | Gallery |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>I</kbd> | Insert Chart… |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>T</kbd> | Theme Studio |

On macOS use <kbd>Cmd</kbd>+<kbd>Alt</kbd>. *SeraPlot: Keyboard Shortcuts* opens VS Code's shortcut editor to rebind them.

---

## Snippets

| Prefix | Description |
|--------|-------------|
| `spi` | import seraplot as sp |
| `spconfig` | Full <code>sp.config(...)</code> block |
| `spbar` `spbarh` `sphbar` `spgroupbar` `spstackbar` | Bar charts: vertical, horizontal, grouped, stacked |
| `spline` `spmultiline` `sparea` | Line and area charts |
| `spscatter` `spbubble` `sphist` `spbox` `spviolin` `spkde` `spridge` | Distributions and scatter plots |
| `sppie` `spdonut` `sptreemap` `spsunburst` `spfunnel` `spwaterfall` | Part-to-whole charts |
| `spscatter3d` `spbar3d` `spline3d` `spheat3d` `spglobe` | 3D charts and the globe |
| `spmap` `spchoro` | Bubble map and choropleth |
| `spauto` `spdrift` `spkmeans` `spdbscan` `sppipe` `spgrid` `sptts` | AutoML, drift, clustering, pipelines, grid search, train/test split |
| `spdemo` | A complete demo file |

---

## Settings

| Key | Default | Description |
|-----|---------|-------------|
| `seraplot.pythonPath` | `python` | Python interpreter used for previews |
| `seraplot.nodePath` | `node` | Node.js used for JavaScript and TypeScript previews |
| `seraplot.dotnetPath` | `dotnet` | dotnet CLI used for C# previews (runs the nearest <code>.csproj</code>) |
| `seraplot.autoReload` | `true` | Re-render on save |
| `seraplot.liveType` | `true` | Re-render as you type, debounced 800 ms |
| `seraplot.previewMode` | `panel` | Where the preview opens: <code>panel</code>, <code>tab</code> or <code>window</code> |
| `seraplot.previewColumn` | `beside` | Editor column used in <code>tab</code> mode |
| `seraplot.previewOnOpen` | `false` | Open the preview when a Python file opens |
| `seraplot.autoOpenPreview` | `true` | Open the preview the first time a chart is inserted |
| `seraplot.timeout` | `30000` | Preview script timeout in ms |
| `seraplot.defaultPalette` | 6 colors | Theme Studio default palette |
| `seraplot.defaultBackground` | `#0f172a` | Theme Studio default background |
| `seraplot.statusBar` | `true` | Show the SeraPlot status-bar item |
| `seraplot.wheelPath` | — | A local SeraPlot <code>.whl</code> to preview against |
| `seraplot.wheelAutoReload` | `true` | Reinstall when that wheel changes on disk |

Set `seraplot.pythonPath` to your project venv, e.g.
`${workspaceFolder}/.venv/Scripts/python.exe` on Windows or
`${workspaceFolder}/.venv/bin/python` on macOS / Linux.

---

## How the preview works

1. The active file runs in a child process: Python with `seraplot.pythonPath`, JavaScript and TypeScript with `seraplot.nodePath`, C# with `dotnet run` on the nearest project.
2. Every SeraPlot chart it creates is exported to HTML.
3. The charts are shown in the preview, as a panel, a tab or a floating window; with several charts, numbered chips switch and reorder them.
4. With `seraplot.autoReload` the preview re-runs on save, and with `seraplot.liveType` as you type.

> The preview is sandboxed in a Webview — no network access, no `eval`. Charts are CSP-safe (see [`config/csp.md`](../config/csp.md)).

Prefer a full data studio with a grid, notebooks and dashboards? See [Sera Desktop](desktop.md).

---

## Source

Repository: <https://github.com/SeraWorkspace/seraplot-extention-vsce>

License: MIT.

</div>

<div class="lang-fr">

Extension officielle **SeraPlot** pour Visual Studio Code — aperçu en direct pour Python, JavaScript, TypeScript et C#, un chart studio, un theme studio, une galerie, des snippets et un playground WebAssembly.

**Marketplace** : <https://marketplace.visualstudio.com/items?itemName=feur25.seraplot-vscode>

---

## Installation

<div class="sp-isw">
<div class="sp-isw-hdr">
<button class="sp-isw-tab on" onclick="spIsw('fr','mp',this)">🛒 Marketplace</button>
<button class="sp-isw-tab" onclick="spIsw('fr','vsix',this)">📦 Fichier .vsix</button>
</div>
<div class="sp-isw-body">

<div id="sp-isw-fr-mp" class="sp-isw-pane on">
<p class="sp-isw-desc">Depuis la palette de commandes ou un terminal — sans navigateur :</p>
<pre><code>ext install feur25.seraplot-vscode</code></pre>
<p class="sp-isw-desc" style="margin-top:12px">Ou depuis la vue Extensions <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>X</kbd>, cherchez <strong>SeraPlot</strong> :</p>
<a class="sp-mkt-btn" href="https://marketplace.visualstudio.com/items?itemName=feur25.seraplot-vscode" target="_blank" rel="noopener">Ouvrir dans le Marketplace VS Code →</a>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">💡</span>
<span>L'extension détecte automatiquement votre environnement Python via <code>seraplot.pythonPath</code>. Fonctionne sur Windows, macOS et Linux.</span>
</div>
</div>

<div id="sp-isw-fr-vsix" class="sp-isw-pane">
<p class="sp-isw-desc">Téléchargez le <code>.vsix</code> depuis la <a href="https://github.com/SeraWorkspace/seraplot-extention-vsce/releases/latest" target="_blank" rel="noopener">page des releases GitHub</a>, puis installez via le terminal :</p>
<pre data-release="SeraWorkspace/seraplot-extention-vsce" data-version="{{latest SeraWorkspace/seraplot-extention-vsce}}"><code class="language-bash">code --install-extension seraplot-vscode-{{latest SeraWorkspace/seraplot-extention-vsce}}.vsix</code></pre>
<p class="sp-isw-desc" style="margin-top:12px">Ou glissez-déposez le fichier <code>.vsix</code> directement dans le panneau Extensions de VS Code.</p>
<div class="sp-isw-note">
<span class="sp-isw-note-ico">📦</span>
<span>Idéal pour les environnements hors ligne, les proxys d'entreprise, ou pour figer une version spécifique sans passer par le Marketplace.</span>
</div>
</div>

</div>
</div>

---

## Commandes

Toutes les commandes sont dans la palette (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd>) et dans le panneau **SeraPlot** de la barre d'activité, avec *Quick Actions*, la *Chart Gallery* et les *Recent Files*.

| ID | Titre | Description |
|----|-------|-------------|
| `seraplot.preview` | SeraPlot: Live Preview | Affiche tous les graphiques du fichier Python, JavaScript, TypeScript ou C# courant dans un panneau |
| `seraplot.refreshPreview` | SeraPlot: Refresh Preview | Force un nouveau rendu |
| `seraplot.togglePreview` | SeraPlot: Toggle Live Preview | Ouvre ou ferme l'aperçu |
| `seraplot.previewMode` | SeraPlot: Switch Preview Mode | Fait passer l'aperçu de panneau à onglet puis fenêtre |
| `seraplot.previewFloat` | SeraPlot: Float Preview to New Window | Détache l'aperçu dans sa propre fenêtre, par exemple sur un second écran |
| `seraplot.chartStudio` | SeraPlot: Open Chart Studio | Choisir un graphique et sa variante, remplir ses paramètres et chaîner des méthodes, puis insérer le code |
| `seraplot.methodToggle` | SeraPlot: Method Toggle | Constructeur de chaîne de méthodes, limité à celles qui changent le graphique choisi |
| `seraplot.gallery` | SeraPlot: Open Gallery | Cartes de toutes les familles de graphiques, avec recherche, favoris et dossiers |
| `seraplot.themeStudio` | SeraPlot: Open Theme Studio | Éditeur visuel de chaque option de <code>sp.config(...)</code>, et des couleurs de l'extension |
| `seraplot.wasmPlayground` | SeraPlot: WASM Playground | Essayer les graphiques dans le moteur WebAssembly embarqué, sans Python |
| `seraplot.insertChart` | SeraPlot: Insert Chart… | Choisir un graphique et l'insérer au curseur |
| `seraplot.insertConfig` | SeraPlot: Insert sp.config(…) | Insérer un bloc de configuration complet |
| `seraplot.newDemo` | SeraPlot: New Demo File | Créer un fichier de démarrage |
| `seraplot.exportHtml` | SeraPlot: Export Preview as HTML | Enregistrer le graphique rendu en page autonome |
| `seraplot.autoInstall` | SeraPlot: Install / Update SeraPlot | Choisir Python (PyPI), Node.js (npm) ou C# (NuGet), puis une version |
| `seraplot.useWheel` | SeraPlot: Drop / Use Wheel (.whl) | Utiliser une wheel SeraPlot locale dans un cache isolé |
| `seraplot.refreshCatalog` | SeraPlot: Refresh Framework Catalog | Relire les graphiques et méthodes du SeraPlot installé |
| `seraplot.checkInstall` | SeraPlot: Check Installation | Vérifier que Python et SeraPlot sont accessibles |
| `seraplot.sysmon` | SeraPlot: Monitor System | Utilisation CPU, RAM et disque pendant le rendu |
| `seraplot.keyboardShortcuts` | SeraPlot: Keyboard Shortcuts | Ouvrir l'éditeur de raccourcis de VS Code filtré sur SeraPlot |

Le bouton **Live Preview** apparaît aussi dans la barre de titre de l'éditeur et dans la barre d'état.

---

## Raccourcis clavier

| Touches | Commande |
|---------|----------|
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>P</kbd> | Live Preview |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>R</kbd> | Refresh Preview |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | Chart Studio |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>G</kbd> | Gallery |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>I</kbd> | Insert Chart… |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>T</kbd> | Theme Studio |

Sous macOS, <kbd>Cmd</kbd>+<kbd>Alt</kbd>. *SeraPlot: Keyboard Shortcuts* ouvre l'éditeur de raccourcis de VS Code pour les modifier.

---

## Snippets

| Préfixe | Description |
|---------|-------------|
| `spi` | import seraplot as sp |
| `spconfig` | Bloc <code>sp.config(...)</code> complet |
| `spbar` `spbarh` `sphbar` `spgroupbar` `spstackbar` | Barres : verticales, horizontales, groupées, empilées |
| `spline` `spmultiline` `sparea` | Courbes et aires |
| `spscatter` `spbubble` `sphist` `spbox` `spviolin` `spkde` `spridge` | Distributions et nuages de points |
| `sppie` `spdonut` `sptreemap` `spsunburst` `spfunnel` `spwaterfall` | Graphiques de répartition |
| `spscatter3d` `spbar3d` `spline3d` `spheat3d` `spglobe` | Graphiques 3D et globe |
| `spmap` `spchoro` | Carte à bulles et choroplèthe |
| `spauto` `spdrift` `spkmeans` `spdbscan` `sppipe` `spgrid` `sptts` | AutoML, dérive, clustering, pipelines, grid search, découpage train/test |
| `spdemo` | Un fichier de démo complet |

---

## Paramètres

| Clé | Défaut | Description |
|-----|--------|-------------|
| `seraplot.pythonPath` | `python` | Interpréteur Python utilisé pour les aperçus |
| `seraplot.nodePath` | `node` | Node.js utilisé pour les aperçus JavaScript et TypeScript |
| `seraplot.dotnetPath` | `dotnet` | CLI dotnet utilisée pour les aperçus C# (lance le <code>.csproj</code> le plus proche) |
| `seraplot.autoReload` | `true` | Nouveau rendu à chaque sauvegarde |
| `seraplot.liveType` | `true` | Nouveau rendu pendant la frappe, après 800 ms |
| `seraplot.previewMode` | `panel` | Où s'ouvre l'aperçu : <code>panel</code>, <code>tab</code> ou <code>window</code> |
| `seraplot.previewColumn` | `beside` | Colonne d'éditeur utilisée en mode <code>tab</code> |
| `seraplot.previewOnOpen` | `false` | Ouvrir l'aperçu à l'ouverture d'un fichier Python |
| `seraplot.autoOpenPreview` | `true` | Ouvrir l'aperçu au premier graphique inséré |
| `seraplot.timeout` | `30000` | Délai maximal du script d'aperçu, en ms |
| `seraplot.defaultPalette` | 6 couleurs | Palette par défaut du Theme Studio |
| `seraplot.defaultBackground` | `#0f172a` | Fond par défaut du Theme Studio |
| `seraplot.statusBar` | `true` | Afficher l'élément SeraPlot dans la barre d'état |
| `seraplot.wheelPath` | — | Une wheel SeraPlot locale à utiliser pour les aperçus |
| `seraplot.wheelAutoReload` | `true` | Réinstaller quand cette wheel change sur le disque |

Pointer `seraplot.pythonPath` vers le venv du projet, par exemple
`${workspaceFolder}/.venv/Scripts/python.exe` sous Windows ou
`${workspaceFolder}/.venv/bin/python` sous macOS / Linux.

---

## Fonctionnement de l'aperçu

1. Le fichier actif est exécuté dans un processus enfant : Python avec `seraplot.pythonPath`, JavaScript et TypeScript avec `seraplot.nodePath`, C# avec `dotnet run` sur le projet le plus proche.
2. Chaque graphique SeraPlot créé est exporté en HTML.
3. Les graphiques s'affichent dans l'aperçu, en panneau, en onglet ou en fenêtre flottante ; avec plusieurs graphiques, des pastilles numérotées permettent de passer de l'un à l'autre et de les réordonner.
4. Avec `seraplot.autoReload`, l'aperçu se relance à la sauvegarde, et avec `seraplot.liveType`, pendant la frappe.

> L'aperçu est sandboxé dans un Webview — pas d'accès réseau, pas d'`eval`. Les graphiques sont CSP-safe (voir [`config/csp.md`](../config/csp.md)).

Besoin d'un vrai studio de données, avec grille, notebooks et tableaux de bord ? Voir [Sera Desktop](desktop.md).

---

## Code source

Dépôt : <https://github.com/SeraWorkspace/seraplot-extention-vsce>

Licence : MIT.

</div>

<script>
function spIsw(lang, pane, btn) {
  var wrap = btn.closest('.sp-isw');
  wrap.querySelectorAll('.sp-isw-pane').forEach(function(p) { p.classList.remove('on'); });
  wrap.querySelectorAll('.sp-isw-tab').forEach(function(b) { b.classList.remove('on'); });
  document.getElementById('sp-isw-' + lang + '-' + pane).classList.add('on');
  btn.classList.add('on');
}
(function () {
  var dismissed = false;
  var dragging  = false;
  var dragOX = 0, dragOY = 0;

  var wrap  = document.getElementById('sp-pip-wrap');
  var pip   = document.getElementById('sp-pip-float');
  var close = document.getElementById('sp-pip-close');
  if (!wrap || !pip || !close) return;
  close.addEventListener('click', function () {
    dismissed = true;
    pip.style.transition = 'opacity .3s, transform .3s';
    pip.style.opacity = '0';
    pip.style.transform = 'scale(.7) translate(-10px,10px)';
    setTimeout(function () {
      pip.style.display = 'none';
      pip.style.opacity = '';
      pip.style.transform = '';
      pip.style.transition = '';
      pip.classList.remove('sp-pip-on');
    }, 320);
  });
  pip.addEventListener('mousedown', function (e) {
    if (e.target === close) return;
    dragging = true;
    var r = pip.getBoundingClientRect();
    dragOX = e.clientX - r.left;
    dragOY = e.clientY - r.top;
    pip.style.transition = 'none';
    e.preventDefault();
  });
  document.addEventListener('mousemove', function (e) {
    if (!dragging) return;
    var x = Math.max(0, Math.min(window.innerWidth  - pip.offsetWidth,  e.clientX - dragOX));
    var y = Math.max(0, Math.min(window.innerHeight - pip.offsetHeight, e.clientY - dragOY));
    pip.style.left   = x + 'px';
    pip.style.right  = 'auto';
    pip.style.top    = y + 'px';
    pip.style.bottom = 'auto';
  });
  document.addEventListener('mouseup', function () { dragging = false; });
  pip.addEventListener('touchstart', function (e) {
    if (e.target === close) return;
    var t = e.touches[0];
    var r = pip.getBoundingClientRect();
    dragOX = t.clientX - r.left;
    dragOY = t.clientY - r.top;
    pip.style.transition = 'none';
  }, { passive: true });
  document.addEventListener('touchmove', function (e) {
    if (!pip.classList.contains('sp-pip-on')) return;
    var t = e.touches[0];
    var x = Math.max(0, Math.min(window.innerWidth  - pip.offsetWidth,  t.clientX - dragOX));
    var y = Math.max(0, Math.min(window.innerHeight - pip.offsetHeight, t.clientY - dragOY));
    pip.style.left   = x + 'px';
    pip.style.right  = 'auto';
    pip.style.top    = y + 'px';
    pip.style.bottom = 'auto';
  }, { passive: true });
  var io = new IntersectionObserver(function (entries) {
    var e = entries[0];
    if (!e.isIntersecting && e.boundingClientRect.top < 0 && !dismissed) {
      pip.style.display = 'block';
      pip.style.right  = '24px';
      pip.style.left   = 'auto';
      pip.style.bottom = '24px';
      pip.style.top    = 'auto';
      pip.style.transition = '';
      requestAnimationFrame(function () { pip.classList.add('sp-pip-on'); });
    } else if (e.isIntersecting) {
      pip.classList.remove('sp-pip-on');
      setTimeout(function () {
        if (!pip.classList.contains('sp-pip-on')) pip.style.display = 'none';
      }, 380);
    }
  }, { threshold: 0 });
  io.observe(wrap);
}());
</script>
