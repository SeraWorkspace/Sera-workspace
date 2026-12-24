# Installation

<div class="lang-en">

## Requirements

- Python **3.9+**
- pip 21+

SeraPlot ships as a compiled Rust extension (`.pyd` / `.so`) bundled in the wheel. There is **no compiler required** on the user side — the binary is pre-built for each platform.

---
## Install

<div class="sp-inst-sw">
<div class="sp-inst-tabs">
<button class="sp-inst-tab on" onclick="spInst('en','pip',this)">📦 pip</button>
<button class="sp-inst-tab" onclick="spInst('en','uv',this)">⚡ uv</button>
<button class="sp-inst-tab" onclick="spInst('en','conda',this)">🐍 conda</button>
<button class="sp-inst-tab" onclick="spInst('en','npm',this)">📦 npm</button>
<button class="sp-inst-tab" onclick="spInst('en','nuget',this)">🧩 NuGet</button>
<button class="sp-inst-tab" onclick="spInst('en','maven',this)">☕ Maven</button>
</div>
<div class="sp-inst-body">

<div id="sp-inst-en-pip" class="sp-inst-pane on">
<p class="sp-inst-desc">Standard Python package installer — works in any environment:</p>
<div class="sp-inst-cmds">
<pre><code class="language-bash">pip install seraplot</code></pre>
<pre><code class="language-bash">pip install seraplot</code></pre>
<pre><code class="language-bash">pip install --upgrade seraplot</code></pre>
</div>
<div class="sp-inst-note"><span>💡</span><span>For project isolation, always install inside a virtual environment: <code>python -m venv .venv && .venv\Scripts\activate</code></span></div>
</div>

<div id="sp-inst-en-uv" class="sp-inst-pane">
<div class="sp-inst-tag">⚡ Recommended — 10–100× faster than pip</div>
<p class="sp-inst-desc"><a href="https://github.com/astral-sh/uv" target="_blank" rel="noopener">uv</a> is a next-generation Python package manager written in Rust — resolves and installs packages in milliseconds.</p>
<pre><code class="language-bash">uv add seraplot</code></pre>
<div class="sp-inst-note"><span>💡</span><span>Run <code>pip install uv</code> once to install uv, then use <code>uv add</code> in any project.</span></div>
</div>

<div id="sp-inst-en-conda" class="sp-inst-pane">
<p class="sp-inst-desc">Install from the conda-forge channel, or declare it in your environment file:</p>
<pre><code class="language-bash">conda install -c conda-forge seraplot</code></pre>
<p class="sp-inst-desc" style="margin-top:12px">Or add to <code>environment.yml</code>:</p>
<pre><code class="language-yaml">dependencies:
  - pip:
    - seraplot</code></pre>
</div>

<div id="sp-inst-en-npm" class="sp-inst-pane">
<p class="sp-inst-desc">The Rust core compiled to WebAssembly, called directly — no server, no bridge:</p>
<pre><code class="language-bash">npm install seraplot</code></pre>
<div class="sp-inst-note"><span>💡</span><span>Supports Node.js 18, 20, 22 and 24.</span></div>
</div>

<div id="sp-inst-en-nuget" class="sp-inst-pane">
<p class="sp-inst-desc">P/Invoke bindings over the same compiled Rust library:</p>
<pre><code class="language-bash">dotnet add package SeraPlot</code></pre>
<div class="sp-inst-note"><span>💡</span><span>Targets .NET Framework 4.8, and .NET 6.0 through 10.0.</span></div>
</div>

<div id="sp-inst-en-maven" class="sp-inst-pane">
<p class="sp-inst-desc">JNA bindings over the same compiled Rust library:</p>
<pre><code class="language-xml">&lt;dependency&gt;
  &lt;groupId&gt;io.github.feur25&lt;/groupId&gt;
  &lt;artifactId&gt;seraplot&lt;/artifactId&gt;
  &lt;version&gt;2.8.9&lt;/version&gt;
&lt;/dependency&gt;</code></pre>
<div class="sp-inst-note"><span>💡</span><span>Supports Java 8 and newer.</span></div>
</div>

</div>
</div>

---

## Why the install is this simple

SeraPlot has **one required Python dependency, NumPy**. Everything else ships inside the Rust extension, and the HTML output embeds its own JavaScript inline instead of loading anything from a CDN.

<div class="sp-why-card">
<div class="sp-why-item">
<strong>🌐 Works offline</strong>
<span>Charts render in air-gapped environments, emails, PDF exports via browser print — no CDN, no internet.</span>
</div>
<div class="sp-why-item">
<strong>🔒 Few conflicts</strong>
<span>NumPy is the only dependency: no <code>pandas</code>, <code>scipy</code> or plotting backend to keep in step with your stack.</span>
</div>
<div class="sp-why-item">
<strong>🚀 All platforms</strong>
<span>Pre-built wheels for Windows, Linux, and macOS. No compiler, no Rust toolchain needed.</span>
</div>
<div class="sp-why-item">
<strong>🪶 One wheel</strong>
<span>One pre-built wheel per platform, about 20 MB, holds the whole engine: every chart family, 3D charts, maps and their region data.</span>
</div>
</div>

</div>
<div class="lang-fr">

## Prérequis

- Python **3.9+**
- pip 21+

SeraPlot se distribue sous forme d'extension Rust compilée (`.pyd` / `.so`) incluse dans le wheel. **Aucun compilateur n'est requis** côté utilisateur — le binaire est pré-compilé pour chaque plateforme.

---
## Installer

<div class="sp-inst-sw">
<div class="sp-inst-tabs">
<button class="sp-inst-tab on" onclick="spInst('fr','pip',this)">📦 pip</button>
<button class="sp-inst-tab" onclick="spInst('fr','uv',this)">⚡ uv</button>
<button class="sp-inst-tab" onclick="spInst('fr','conda',this)">🐍 conda</button>
<button class="sp-inst-tab" onclick="spInst('fr','npm',this)">📦 npm</button>
<button class="sp-inst-tab" onclick="spInst('fr','nuget',this)">🧩 NuGet</button>
<button class="sp-inst-tab" onclick="spInst('fr','maven',this)">☕ Maven</button>
</div>
<div class="sp-inst-body">

<div id="sp-inst-fr-pip" class="sp-inst-pane on">
<p class="sp-inst-desc">Gestionnaire de paquets Python standard — fonctionne dans tous les environnements :</p>
<div class="sp-inst-cmds">
<pre><code class="language-bash">pip install seraplot</code></pre>
<pre><code class="language-bash">pip install seraplot</code></pre>
<pre><code class="language-bash">pip install --upgrade seraplot</code></pre>
</div>
<div class="sp-inst-note"><span>💡</span><span>Pour isoler votre projet, installez toujours dans un environnement virtuel : <code>python -m venv .venv && .venv\Scripts\activate</code></span></div>
</div>

<div id="sp-inst-fr-uv" class="sp-inst-pane">
<div class="sp-inst-tag">⚡ Recommandé — 10 à 100× plus rapide que pip</div>
<p class="sp-inst-desc"><a href="https://github.com/astral-sh/uv" target="_blank" rel="noopener">uv</a> est un gestionnaire de paquets Python nouvelle génération écrit en Rust — résout et installe les paquets en quelques millisecondes.</p>
<pre><code class="language-bash">uv add seraplot</code></pre>
<div class="sp-inst-note"><span>💡</span><span>Exécutez <code>pip install uv</code> une seule fois pour installer uv, puis utilisez <code>uv add</code> dans chaque projet.</span></div>
</div>

<div id="sp-inst-fr-conda" class="sp-inst-pane">
<p class="sp-inst-desc">Installez depuis le canal conda-forge, ou déclarez-le dans votre fichier d'environnement :</p>
<pre><code class="language-bash">conda install -c conda-forge seraplot</code></pre>
<p class="sp-inst-desc" style="margin-top:12px">Ou ajoutez dans <code>environment.yml</code> :</p>
<pre><code class="language-yaml">dependencies:
  - pip:
    - seraplot</code></pre>
</div>

<div id="sp-inst-fr-npm" class="sp-inst-pane">
<p class="sp-inst-desc">Le cœur Rust compilé en WebAssembly, appelé directement — pas de serveur, pas de pont :</p>
<pre><code class="language-bash">npm install seraplot</code></pre>
<div class="sp-inst-note"><span>💡</span><span>Compatible Node.js 18, 20, 22 et 24.</span></div>
</div>

<div id="sp-inst-fr-nuget" class="sp-inst-pane">
<p class="sp-inst-desc">Liaisons P/Invoke vers la même bibliothèque Rust compilée :</p>
<pre><code class="language-bash">dotnet add package SeraPlot</code></pre>
<div class="sp-inst-note"><span>💡</span><span>Compatible .NET Framework 4.8, et .NET 6.0 à 10.0.</span></div>
</div>

<div id="sp-inst-fr-maven" class="sp-inst-pane">
<p class="sp-inst-desc">Liaisons JNA vers la même bibliothèque Rust compilée :</p>
<pre><code class="language-xml">&lt;dependency&gt;
  &lt;groupId&gt;io.github.feur25&lt;/groupId&gt;
  &lt;artifactId&gt;seraplot&lt;/artifactId&gt;
  &lt;version&gt;2.8.9&lt;/version&gt;
&lt;/dependency&gt;</code></pre>
<div class="sp-inst-note"><span>💡</span><span>Compatible Java 8 et plus récent.</span></div>
</div>

</div>
</div>

---

## Pourquoi l'installation est aussi simple

SeraPlot a **une seule dépendance Python requise, NumPy**. Tout le reste est livré dans l'extension Rust, et le HTML embarque son propre JavaScript au lieu de charger quoi que ce soit depuis un CDN.

<div class="sp-why-card">
<div class="sp-why-item">
<strong>🌐 Fonctionne hors ligne</strong>
<span>Les graphiques se génèrent en environnement isolé, dans les e-mails, en impression PDF — sans CDN ni internet.</span>
</div>
<div class="sp-why-item">
<strong>🔒 Peu de conflits</strong>
<span>NumPy est la seule dépendance : pas de <code>pandas</code>, de <code>scipy</code> ni de moteur de rendu à garder synchronisés avec votre stack.</span>
</div>
<div class="sp-why-item">
<strong>🚀 Toutes plateformes</strong>
<span>Wheels pré-compilés pour Windows, Linux et macOS. Aucun compilateur, aucune toolchain Rust requise.</span>
</div>
<div class="sp-why-item">
<strong>🪶 Un seul wheel</strong>
<span>Un wheel pré-compilé par plateforme, d'environ 20 Mo, contient tout le moteur : chaque famille de graphiques, la 3D, les cartes et leurs données de régions.</span>
</div>
</div>

</div>

<script>
function spInst(lang, pane, btn) {
  var wrap = btn.closest('.sp-inst-sw');
  wrap.querySelectorAll('.sp-inst-pane').forEach(function(p) { p.classList.remove('on'); });
  wrap.querySelectorAll('.sp-inst-tab').forEach(function(b) { b.classList.remove('on'); });
  document.getElementById('sp-inst-' + lang + '-' + pane).classList.add('on');
  btn.classList.add('on');
}
</script>

</div>
