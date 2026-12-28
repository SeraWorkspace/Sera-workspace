# Web App (sp.App)

<div class="lang-en">

`sp.App` is a small, dependency-free reactive dashboard server built directly
into the Rust core — no Flask, no Dash, no Node. `.serve()` spins up a
Tokio-based HTTP + WebSocket server (hand-rolled HTTP/1.1 parsing and
RFC&nbsp;6455 framing, no external web framework) that pushes live UI updates
to the browser whenever a registered callback re-runs.

```python
import seraplot as sp

def on_change(period):
    values = {"7d": [12, 19, 15], "30d": [40, 55, 38]}[period]
    chart = sp.line("Sales", labels=["A", "B", "C"], values=values)
    return chart  # .html is extracted automatically

app = sp.App("Sales Dashboard")
app.dropdown("period", ["7d", "30d"], value="7d")
app.chart("out", sp.line("Sales", labels=["A", "B", "C"], values=[12, 19, 15]).html)
app.add_callback(inputs=["period"], output="out", handler=on_change)
app.serve(port=8787)
```

Open `http://127.0.0.1:8787/` — changing the dropdown re-runs `on_change`
server-side and pushes the new chart HTML into the page without a reload.

## How it works

1. `App(title)` creates a single-page app state with an implicit `"/"` page.
   `.page(path, title=None)` registers/switches to additional pages; every
   component call after it attaches to that page until the next `.page()`.
2. Component builders (`dropdown`, `slider`, `button`, `text_input`,
   `checkbox`, `chart`) render server-side HTML for that widget, register its
   initial value, and append it to the current page's layout. All of them
   return `self`, so calls chain.
3. `.add_callback(inputs, output, handler)` wires a Python callable: whenever
   *any* component whose id is in `inputs` changes, `handler` is invoked with
   the **current value of every input, typed to its component** — `float`
   for a `slider`, `bool` for a `checkbox`, `str` for everything else —
   positionally, in the order given to `inputs`. Its return value becomes
   the new HTML for `output` — either a raw string, or any object exposing
   an `.html` attribute (a `Chart` works directly, no `.html` access needed
   on the caller's side).
4. `.interval(seconds, output, handler)` wires a Python callable that fires
   on a server-side timer instead of a client event — no arguments, same
   return contract as a callback. `.push(id, html)` sets a component's HTML
   and broadcasts it to every connected browser immediately, from outside
   any callback (e.g. from a background thread). Both bypass the
   request/response cycle: they reach the browser over the same open
   WebSocket, unprompted.
5. Each browser tab that opens `/ws` gets its own **session** — input values
   are tracked per connection, so two tabs moving the same-id slider don't
   clobber each other's callback inputs.
6. `.auth(username, password)` gates every request (page loads and the `/ws`
   upgrade) behind HTTP Basic Auth; omit it and the app stays open.
7. `.serve(port=8787, host="127.0.0.1")` blocks and starts the server. The
   browser opens a WebSocket to `/ws`; every input interaction sends
   `{"type":"event","id":...,"value":...}`, the server re-runs matching
   callbacks and pushes back `{"type":"update","id":...,"html":...}` — the
   same message an `.interval()` tick or a `.push()` call sends. Plain HTML
   is swapped in place; a chart is mounted in its own auto-sized frame, so
   its scripts (hover, selection, zoom…) run again after every update and two
   charts on one page never interfere — no virtual DOM, no client-side
   framework.

## Chart events, chained callbacks and stores

A chart output is also an input: clicking a mark or drawing a box on a
chart with `select()` hands the callback a `dict`. A callback may update
several outputs at once, read `state=[...]` values without being triggered
by them, write to an invisible `store`, and return `sp.no_update` to leave
an output untouched. Callbacks downstream of a store re-run in dependency
order, each at most once per event.

```python
app = sp.App("Drill-down")
app.dropdown("region", ["North", "South"])
app.store("picked")
app.chart("sales", sp.bar(labels=["A", "B", "C"], values=[3, 5, 2]).select().html)
app.chart("detail")
app.chart("summary")

app.add_callback(["sales"], "picked", lambda ev: ev or sp.no_update)
app.add_callback(
    ["picked"], ["detail", "summary"],
    lambda ev, region: (
        f"<p>{region}: {ev['label']} = {ev['value']}</p>" if ev["type"] == "click"
        else f"<p>{len(ev['points'])} points selected</p>",
        sp.no_update,
    ),
    state=["region"],
)
```

| Event | Payload |
|---|---|
| click | `{"type": "click", "idx": int, "label": str, "value": float \| None, "data": dict}` |
| select | `{"type": "select", "points": [{"idx", "label", "value", "data"}, ...]}` |

## Component reference

| Method | Signature | Notes |
|---|---|---|
| `App(title="SeraPlot App")` | constructor | |
| `.page(path, title=None)` | `(str, str \| None)` | Creates the page on first call, switches the "current page" on every call |
| `.dropdown(id, options, value=None)` | `(str, list[str], str \| None)` | Defaults to `options[0]` if `value` omitted |
| `.slider(id, min, max, step=1.0, value=None)` | `(str, float, float, float, float \| None)` | Defaults to `min` if `value` omitted |
| `.button(id, label)` | `(str, str)` | Emits value `"click"` on press |
| `.text_input(id, value="", placeholder="")` | `(str, str, str)` | |
| `.checkbox(id, label, checked=False)` | `(str, str, bool)` | Emits `"true"`/`"false"` |
| `.chart(id, html="")` | `(str, str)` | Registers an output slot; typically seeded with a `Chart.html` and refreshed via a callback or `.push()` |
| `.add_callback(inputs, output, handler, state=[])` | `(list[str], str \| list[str], Callable, list[str])` | `handler` receives one positional argument per entry in `inputs`, then one per `state`, typed to its component (`float`/`bool`/`str`, `dict` for chart events and stores). With a list of outputs it returns one value per output |
| `.store(id, data=None)` | `(str, Any)` | Invisible per-session JSON value; usable as a callback input, state or output |
| `sp.no_update` | sentinel | Return it (alone or inside the tuple) to leave an output unchanged and stop its cascade |
| `.interval(seconds, output, handler)` | `(float, str, Callable)` | `handler` takes no arguments; fires on a repeating server-side timer, independent of any client event |
| `.push(id, html)` | `(str, str \| Chart)` | Sets `id`'s HTML and broadcasts it to every open connection immediately |
| `.auth(username, password)` | `(str, str)` | Gates every request behind HTTP Basic Auth |
| `.serve(port=8787, host="127.0.0.1")` | `(int, str)` | Blocking call |

</div>

<div class="lang-fr">

`sp.App` est un petit serveur de tableau de bord réactif, sans dépendance,
intégré directement au cœur Rust — pas de Flask, pas de Dash, pas de Node.
`.serve()` démarre un serveur HTTP + WebSocket basé sur Tokio (parsing
HTTP/1.1 et trames RFC&nbsp;6455 écrits à la main, sans framework web
externe) qui pousse les mises à jour de l'interface vers le navigateur à
chaque nouvelle exécution d'un callback enregistré.

```python
import seraplot as sp

def on_change(period):
    values = {"7d": [12, 19, 15], "30d": [40, 55, 38]}[period]
    chart = sp.line("Ventes", labels=["A", "B", "C"], values=values)
    return chart  # .html est extrait automatiquement

app = sp.App("Tableau de bord Ventes")
app.dropdown("period", ["7d", "30d"], value="7d")
app.chart("out", sp.line("Ventes", labels=["A", "B", "C"], values=[12, 19, 15]).html)
app.add_callback(inputs=["period"], output="out", handler=on_change)
app.serve(port=8787)
```

Ouvrez `http://127.0.0.1:8787/` — changer le menu déroulant relance
`on_change` côté serveur et pousse le nouveau HTML du graphique dans la page
sans rechargement.

## Fonctionnement

1. `App(title)` crée un état d'application avec une page implicite `"/"`.
   `.page(path, title=None)` enregistre/bascule vers d'autres pages ; chaque
   appel de composant suivant s'attache à cette page jusqu'au `.page()`
   suivant.
2. Les constructeurs de composants (`dropdown`, `slider`, `button`,
   `text_input`, `checkbox`, `chart`) génèrent le HTML côté serveur du
   widget, enregistrent sa valeur initiale et l'ajoutent à la mise en page de
   la page courante. Tous retournent `self`, donc les appels s'enchaînent.
3. `.add_callback(inputs, output, handler)` relie un callable Python : dès
   qu'un composant dont l'id figure dans `inputs` change, `handler` est
   appelé avec la **valeur courante de chaque input, typée selon son
   composant** — `float` pour un `slider`, `bool` pour une `checkbox`, `str`
   pour le reste — en positionnel, dans l'ordre de `inputs`. Sa valeur de
   retour devient le nouveau HTML de `output` — une chaîne brute, ou tout
   objet exposant un attribut `.html` (un `Chart` fonctionne directement,
   sans accès `.html` côté appelant).
4. `.interval(seconds, output, handler)` relie un callable Python déclenché
   par un minuteur côté serveur plutôt qu'un événement client — sans
   argument, même contrat de retour qu'un callback. `.push(id, html)` fixe
   le HTML d'un composant et le diffuse immédiatement à toutes les
   connexions ouvertes, depuis l'extérieur de tout callback (par ex. depuis
   un thread d'arrière-plan). Les deux contournent le cycle
   requête/réponse : ils atteignent le navigateur sur le même WebSocket
   ouvert, sans sollicitation préalable.
5. Chaque onglet de navigateur qui ouvre `/ws` obtient sa propre
   **session** — les valeurs des inputs sont suivies par connexion, donc
   deux onglets qui modifient un slider de même id ne s'écrasent pas
   mutuellement dans les callbacks.
6. `.auth(username, password)` protège chaque requête (chargements de page
   et upgrade `/ws`) derrière une authentification HTTP Basic ; omise,
   l'application reste ouverte.
7. `.serve(port=8787, host="127.0.0.1")` bloque et démarre le serveur. Le
   navigateur ouvre un WebSocket vers `/ws` ; chaque interaction envoie
   `{"type":"event","id":...,"value":...}`, le serveur relance les callbacks
   correspondants et repousse `{"type":"update","id":...,"html":...}` — le
   même message qu'envoie un tick `.interval()` ou un appel `.push()`. Le
   HTML simple est remplacé sur place ; un graphique est monté dans son
   propre cadre auto-dimensionné, donc ses scripts (survol, sélection, zoom…)
   se relancent après chaque mise à jour et deux graphiques d'une même page
   ne se gênent jamais — pas de DOM virtuel, pas de framework côté client.

## Événements de graphique, callbacks chaînés et stores

Une sortie graphique est aussi une entrée : cliquer une marque ou tracer
un cadre sur un graphique avec `select()` transmet un `dict` au callback. Un
callback peut mettre à jour plusieurs sorties à la fois, lire des valeurs
`state=[...]` sans être déclenché par elles, écrire dans un `store`
invisible et renvoyer `sp.no_update` pour laisser une sortie intacte. Les
callbacks en aval d'un store se relancent dans l'ordre des dépendances,
chacun au plus une fois par événement.

```python
app = sp.App("Exploration")
app.dropdown("region", ["Nord", "Sud"])
app.store("picked")
app.chart("sales", sp.bar(labels=["A", "B", "C"], values=[3, 5, 2]).select().html)
app.chart("detail")
app.chart("summary")

app.add_callback(["sales"], "picked", lambda ev: ev or sp.no_update)
app.add_callback(
    ["picked"], ["detail", "summary"],
    lambda ev, region: (
        f"<p>{region} : {ev['label']} = {ev['value']}</p>" if ev["type"] == "click"
        else f"<p>{len(ev['points'])} points sélectionnés</p>",
        sp.no_update,
    ),
    state=["region"],
)
```

| Événement | Contenu |
|---|---|
| clic | `{"type": "click", "idx": int, "label": str, "value": float \| None, "data": dict}` |
| select | `{"type": "select", "points": [{"idx", "label", "value", "data"}, ...]}` |

## Référence des composants

| Méthode | Signature | Remarques |
|---|---|---|
| `App(title="SeraPlot App")` | constructeur | |
| `.page(path, title=None)` | `(str, str \| None)` | Crée la page au premier appel, bascule la « page courante » à chaque appel |
| `.dropdown(id, options, value=None)` | `(str, list[str], str \| None)` | Vaut `options[0]` par défaut si `value` omis |
| `.slider(id, min, max, step=1.0, value=None)` | `(str, float, float, float, float \| None)` | Vaut `min` par défaut si `value` omis |
| `.button(id, label)` | `(str, str)` | Émet la valeur `"click"` au clic |
| `.text_input(id, value="", placeholder="")` | `(str, str, str)` | |
| `.checkbox(id, label, checked=False)` | `(str, str, bool)` | Émet `"true"`/`"false"` |
| `.chart(id, html="")` | `(str, str)` | Enregistre un emplacement de sortie ; généralement initialisé avec un `Chart.html` et rafraîchi via un callback ou `.push()` |
| `.add_callback(inputs, output, handler, state=[])` | `(list[str], str \| list[str], Callable, list[str])` | `handler` reçoit un argument positionnel par entrée de `inputs`, puis un par `state`, typé selon son composant (`float`/`bool`/`str`, `dict` pour les événements de graphique et les stores). Avec une liste de sorties, il renvoie une valeur par sortie |
| `.store(id, data=None)` | `(str, Any)` | Valeur JSON invisible, propre à chaque session ; utilisable comme entrée, état ou sortie de callback |
| `sp.no_update` | sentinelle | À renvoyer (seule ou dans le tuple) pour laisser une sortie inchangée et arrêter sa cascade |
| `.interval(seconds, output, handler)` | `(float, str, Callable)` | `handler` ne prend aucun argument ; se déclenche sur un minuteur serveur répétitif, indépendant de tout événement client |
| `.push(id, html)` | `(str, str \| Chart)` | Fixe le HTML de `id` et le diffuse à toutes les connexions ouvertes immédiatement |
| `.auth(username, password)` | `(str, str)` | Protège chaque requête derrière une authentification HTTP Basic |
| `.serve(port=8787, host="127.0.0.1")` | `(int, str)` | Appel bloquant |

</div>
