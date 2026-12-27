use super::js::{
    SP_BAR_SCALE_JS, SP_EXPORT_PNG_JS, SP_FRAMES_JS, SP_RANGE_BUTTONS_JS,
    SP_RANGE_SLIDER_JS, SP_SECONDARY_Y_JS,
};
use super::apply::model_snippet;
use crate::plot::interaction::{Gesture, Selection};
use crate::{json_str, Chart};
#[allow(unused_imports)]
use seraplot_macros::{sera_doc, sera_impl, sera_sig};

#[sera_impl]
impl Chart {
    #[sera_doc(
        category = "chart_method",
        aliases("export_png_button", "download_png", "png_download"),
        file = "charts/export.md",
        en = "Adds a PNG download button to the chart. Clicking it rasterizes the SVG to a canvas, then triggers a PNG download without a server.",
        fr = "Ajoute un bouton de téléchargement PNG au graphique. Au clic, le SVG est rasterise dans un canvas puis telecharge en PNG sans serveur."
    )]
    pub fn png_button(&self) -> Chart {
        self.propagate(crate::html::hover::inject_before_body(&self.html, &format!("<script>{}</script></body>", SP_EXPORT_PNG_JS)))
    }

    #[sera_doc(
        category = "chart_method",
        aliases("selection", "select_range", "focus_on"),
        file = "charts/chart.md",
        en = "Turns on box selection, off by default. Drag a box and the chart is laid out again for that part only: the axes take the new range with round ticks, and the other marks leave the page until the view is reset. A thin box selects one axis. On a chart without axes, the picked marks fill the view. Double-click or Escape restores the whole chart. With zoom(), dragging moves the view and Shift+drag selects.",
        fr = "Active la sélection rectangulaire, désactivée par défaut. Tracez un cadre et le graphique est redessiné pour cette partie seulement : les axes prennent la nouvelle plage avec des graduations rondes, et les autres éléments quittent la page jusqu'à la réinitialisation. Un cadre très fin sélectionne un seul axe. Sur un graphique sans axes, les éléments choisis remplissent la vue. Double-clic ou Échap rétablit le graphique entier. Avec zoom(), glisser déplace la vue et Maj+glisser sélectionne."
    )]
    pub fn select(&self) -> Chart {
        self.propagate(Selection.apply(&self.html))
    }

    #[sera_doc(
        category = "chart_method",
        aliases("box_select", "rect_select", "rubber_band"),
        file = "charts/chart.md",
        en = "Turns on box selection. Same method as select(), kept under its first name.",
        fr = "Active la sélection rectangulaire. Même méthode que select(), conservée sous son premier nom."
    )]
    pub fn lasso(&self) -> Chart {
        self.select()
    }

    #[sera_doc(
        category = "chart_method",
        aliases("time_slider", "slider", "filter_range", "date_range"),
        file = "charts/chart.md",
        en = "Appends a dual-handle range slider below the chart. Dragging the handles filters visible data elements by index.",
        fr = "Ajoute un curseur de plage a deux poignees sous le graphique. Les poignees filtrent les elements visibles par indice."
    )]
    pub fn range_slider(&self) -> Chart {
        self.propagate(crate::html::hover::inject_before_body(&self.html, &format!("<script>{}</script></body>", SP_RANGE_SLIDER_JS)))
    }

    #[sera_doc(
        category = "chart_method",
        aliases("time_range_buttons", "date_buttons", "range_selector", "quick_range"),
        file = "charts/chart.md",
        en = "Appends 1M / 6M / YTD / 1Y / All preset range buttons below the chart. If data-point labels parse as dates (native Date.parse, no external dependency), buttons filter by real calendar range from the last point; otherwise they fall back to an equivalent proportional window over the index range.",
        fr = "Ajoute des boutons de plage predefinis 1M / 6M / YTD / 1A / Tout sous le graphique. Si les etiquettes des points se parsent comme des dates (Date.parse natif, sans dependance externe), les boutons filtrent par vraie plage calendaire depuis le dernier point ; sinon ils retombent sur une fenetre proportionnelle equivalente sur la plage d'index."
    )]
    pub fn range_buttons(&self) -> Chart {
        self.propagate(crate::html::hover::inject_before_body(&self.html, &format!("<script>{}</script></body>", SP_RANGE_BUTTONS_JS)))
    }

    #[sera_doc(
        category = "chart_method",
        aliases("animate_frames", "play", "frame_animation", "slider_animation"),
        file = "charts/chart.md",
        en = "Adds data-frame animation controls with play, pause, step and timeline slider controls. Each frame is a list of values that replaces the current bar heights with a smooth transition.",
        fr = "Ajoute des controles d'animation par frames avec lecture, pause, pas et slider temporel. Chaque frame est une liste de valeurs qui remplace les hauteurs de barres avec une transition fluide.",
        param(
            name = "frames",
            ty = "list[list[float]]",
            en = "List of frames; each frame is a list of values with the same length as the chart data.",
            fr = "Liste de frames ; chaque frame contient des valeurs de meme longueur que les donnees du graphique."
        ),
        param(
            name = "speed_ms",
            ty = "int",
            en = "Duration between frames in milliseconds. Default: 600.",
            fr = "Duree entre frames en millisecondes. Defaut : 600."
        ),
        param(
            name = "labels",
            ty = "list[str] | None",
            en = "Optional label shown next to the slider for each frame. Default: None.",
            fr = "Etiquette optionnelle affichee pres du slider pour chaque frame. Défaut : None."
        )
    )]
    #[sera_sig(frames, speed_ms = 600, labels = None)]
    pub fn frames(
        &self,
        frames: Vec<Vec<f64>>,
        speed_ms: i64,
        labels: Option<Vec<String>>,
    ) -> Chart {
        let frames_json = {
            let inner: Vec<String> = frames
                .iter()
                .map(|fr| {
                    format!(
                        "[{}]",
                        fr.iter()
                            .map(|v| v.to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                })
                .collect();
            format!("[{}]", inner.join(","))
        };
        let labels_json = match &labels {
            Some(v) => format!(
                "[{}]",
                v.iter().map(|l| json_str(l)).collect::<Vec<_>>().join(",")
            ),
            None => "[]".into(),
        };
        let snippet = format!(
            "<script>window.__sp_frames__={{f:{},s:{},l:{}}};{}</script></body>",
            frames_json,
            speed_ms.max(50),
            labels_json,
            SP_FRAMES_JS
        );
        self.propagate(crate::html::hover::inject_before_body(&self.html, &snippet))
    }

    #[sera_doc(
        category = "chart_method",
        aliases("y2", "right_axis", "dual_axis", "twin_axis", "second_axis"),
        file = "charts/chart.md",
        en = "Overlays a second line series mapped to an independent right-side Y axis. Useful for comparing series with different scales on the same chart.",
        fr = "Superpose une deuxieme serie en ligne sur un axe Y droit independant. Utile pour comparer des series avec des echelles differentes sur le meme graphique.",
        param(
            name = "values",
            ty = "list[float]",
            en = "Data values for the secondary series. Must match the primary series length.",
            fr = "Valeurs de la serie secondaire. Doit correspondre a la longueur de la serie principale."
        ),
        param(
            name = "color",
            ty = "str | None",
            en = "Line and axis color. Default: #f59e0b.",
            fr = "Couleur de la ligne et de l'axe. Defaut : #f59e0b."
        ),
        param(
            name = "label",
            ty = "str | None",
            en = "Optional right-axis label. Default: None.",
            fr = "Etiquette optionnelle pour l'axe droit. Défaut : None."
        )
    )]
    #[sera_sig(values, color = None, label = None)]
    pub fn secondary_y(&self, values: Vec<f64>, color: Option<&str>, label: Option<&str>) -> Chart {
        let vals_json = format!(
            "[{}]",
            values
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(",")
        );
        let label_json = match label {
            Some(l) => json_str(l),
            None => "null".into(),
        };
        let snippet = model_snippet(
            &format!(
                "window.__sp_sec_y__={{v:{},c:{},l:{}}};",
                vals_json,
                json_str(color.unwrap_or("#f59e0b")),
                label_json
            ),
            SP_SECONDARY_Y_JS,
        );
        self.propagate(crate::html::hover::inject_before_body(&self.html, &snippet))
    }

    #[sera_doc(
        category = "chart_method",
        aliases("visual_scale", "bar_heights", "scale_bars"),
        file = "charts/chart.md",
        en = "Applies per-bar visual height scale factors without changing data values. A factor of 2.0 doubles the bar height; 0.5 halves it. Use dev() SCALE mode to find values interactively.",
        fr = "Applique des facteurs d'echelle visuels par barre sans modifier les valeurs de donnees. Un facteur de 2.0 double la hauteur; 0.5 la reduit de moitie. Utilisez le mode SCALE de dev() pour trouver les valeurs.",
        param(name = "factors", ty = "list[float]", en = "Scale factor per bar in data order. Length must match the number of bars.", fr = "Facteur d'echelle par barre dans l'ordre des donnees. La longueur doit correspondre au nombre de barres.")
    )]
    #[sera_sig(factors)]
    pub fn bar_scale(&self, factors: Vec<f64>) -> Chart {
        let json = format!(
            "[{}]",
            factors
                .iter()
                .map(|f| format!("{:.4}", f))
                .collect::<Vec<_>>()
                .join(",")
        );
        let snippet = format!(
            "<script>window.__sp_bar_scale__={};{}</script></body>",
            json, SP_BAR_SCALE_JS
        );
        self.propagate(crate::html::hover::inject_before_body(&self.html, &snippet))
    }

    #[sera_doc(
        category = "chart_method",
        aliases("add_image", "overlay_media", "attach_media", "media"),
        file = "charts/chart.md",
        en = "Attaches an image, video or text block on top of any chart — a logo, a photo, a short clip or a caption. Place it either with canvas fractions (x, y, width and height are 0.0-1.0 of the chart canvas) or by anchoring it to a chart element or group: a category label, an index or index range, a series, the max/min/first/last value, the title, the legend, the plot area or the whole chart. An anchored overlay follows its target when the chart is resized or rearranged, falls back to x/y when the target does not exist, and can be nudged with dx/dy. With draggable=True it can be moved with the mouse (double-click resets it). src accepts a data: URI, a local file path (embedded automatically) or a URL; for kind='text', src is the text itself.",
        fr = "Attache une image, une video ou un bloc de texte par-dessus n'importe quel graphique — un logo, une photo, un court clip ou une legende. Placez-le soit en fractions du canevas (x, y, width et height entre 0.0 et 1.0 du canevas), soit en l'ancrant a un element ou un groupe du graphique : une etiquette de categorie, un index ou une plage d'index, une serie, la valeur max/min/premiere/derniere, le titre, la legende, la zone de trace ou le graphique entier. Une incrustation ancree suit sa cible quand le graphique est redimensionne ou reorganise, revient a x/y si la cible n'existe pas, et se decale avec dx/dy. Avec draggable=True elle se deplace a la souris (double-clic pour la replacer). src accepte une URI data:, un chemin de fichier local (integre automatiquement) ou une URL ; pour kind='text', src est le texte lui-meme.",
        param(name = "kind", ty = "str", en = "'image', 'video' or 'text'.", fr = "'image', 'video' ou 'text'."),
        param(name = "src", ty = "str", en = "Data URI, local file path, URL, or raw text (for kind='text').", fr = "URI data, chemin de fichier local, URL, ou texte brut (pour kind='text')."),
        param(name = "x", ty = "float", en = "Left position as a fraction of chart width, used when there is no anchor or the anchor is not found. Default 0.5.", fr = "Position gauche en fraction de la largeur du graphique, utilisee sans ancre ou si l'ancre est introuvable. Defaut 0.5."),
        param(name = "y", ty = "float", en = "Top position as a fraction of chart height, used when there is no anchor or the anchor is not found. Default 0.5.", fr = "Position haute en fraction de la hauteur du graphique, utilisee sans ancre ou si l'ancre est introuvable. Defaut 0.5."),
        param(name = "width", ty = "float", en = "Width as a fraction of chart width. Default 0.2.", fr = "Largeur en fraction de la largeur du graphique. Defaut 0.2."),
        param(name = "height", ty = "float", en = "Height as a fraction of chart height. Default 0.2.", fr = "Hauteur en fraction de la hauteur du graphique. Defaut 0.2."),
        param(name = "shape", ty = "str", en = "'rect' or 'circle'. Default 'rect'.", fr = "'rect' ou 'circle'. Defaut 'rect'."),
        param(name = "opacity", ty = "float", en = "Opacity 0.0-1.0. Default 1.0.", fr = "Opacite 0.0-1.0. Defaut 1.0."),
        param(name = "anchor", ty = "str | None", en = "Element or group to attach to: a category label ('Aug' or 'label:Aug'), 'index:3' or 'index:2-5', 'series:0' or 'series:Web', 'max', 'min', 'first', 'last', 'title', 'legend', 'plot', 'chart', 'x_axis' or 'y_axis'. Default None (use x/y).", fr = "Element ou groupe auquel s'attacher : une etiquette de categorie ('Aug' ou 'label:Aug'), 'index:3' ou 'index:2-5', 'series:0' ou 'series:Web', 'max', 'min', 'first', 'last', 'title', 'legend', 'plot', 'chart', 'x_axis' ou 'y_axis'. Defaut None (x/y)."),
        param(name = "position", ty = "str", en = "Placement relative to the anchor: 'above', 'below', 'left', 'right', 'center', 'top', 'bottom', 'top-left', 'top-right', 'bottom-left' or 'bottom-right' (the last six sit inside the anchor's box). Default 'above'.", fr = "Placement par rapport a l'ancre : 'above', 'below', 'left', 'right', 'center', 'top', 'bottom', 'top-left', 'top-right', 'bottom-left' ou 'bottom-right' (les six derniers restent a l'interieur de la boite de l'ancre). Defaut 'above'."),
        param(name = "dx", ty = "float", en = "Horizontal offset in chart pixels, added to the computed position. Default 0.", fr = "Decalage horizontal en pixels du graphique, ajoute a la position calculee. Defaut 0."),
        param(name = "dy", ty = "float", en = "Vertical offset in chart pixels, added to the computed position. Default 0.", fr = "Decalage vertical en pixels du graphique, ajoute a la position calculee. Defaut 0."),
        param(name = "draggable", ty = "bool", en = "Let the reader drag the overlay with the mouse; its fractional position is shown while dragging and double-click resets it. Default False.", fr = "Permet de deplacer l'incrustation a la souris ; sa position en fractions s'affiche pendant le deplacement et un double-clic la replace. Defaut False.")
    )]
    #[sera_sig(kind, src, x = 0.5, y = 0.5, width = 0.2, height = 0.2, shape = "rect", opacity = 1.0, anchor = None, position = "above", dx = 0.0, dy = 0.0, draggable = false)]
    #[allow(clippy::too_many_arguments)]
    pub fn add_media(
        &self,
        kind: &str,
        src: &str,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        shape: &str,
        opacity: f64,
        anchor: Option<&str>,
        position: &str,
        dx: f64,
        dy: f64,
        draggable: bool,
    ) -> Chart {
        self.propagate(
            crate::html::media_overlay::MediaSpec::new(kind, src)
                .at(x, y, width, height)
                .styled(shape, opacity)
                .anchored(anchor, position, dx, dy)
                .draggable(draggable)
                .render(&self.html),
        )
    }
}
