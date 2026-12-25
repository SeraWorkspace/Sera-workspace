use crate::Chart;
use seraplot_macros::sera_impl;
use serde::Serialize;

const SCRIPT: &str = include_str!("assets/unified_hover.js");
const STYLE: &str = include_str!("assets/unified_hover.css");

#[derive(Serialize)]
struct Series<'a> {
    name: String,
    values: &'a [f64],
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<&'a str>,
}

#[derive(Serialize)]
struct UnifiedHover<'a> {
    x: &'a [String],
    series: Vec<Series<'a>>,
    total: bool,
    sort: &'a str,
}

impl<'a> UnifiedHover<'a> {
    fn new(
        x: &'a [String],
        values: &'a [Vec<f64>],
        names: &'a [String],
        notes: &'a [String],
        total: bool,
        sort: &'a str,
    ) -> Self {
        let series = values
            .iter()
            .enumerate()
            .map(|(i, values)| Series {
                name: names
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| format!("Series {}", i + 1)),
                values,
                note: notes.get(i).map(String::as_str).filter(|n| !n.is_empty()),
            })
            .collect();

        Self {
            x,
            series,
            total,
            sort,
        }
    }

    fn json(&self) -> String {
        serde_json::to_string(self)
            .unwrap_or_else(|_| "null".to_string())
            .replace("</", "<\\/")
    }
}

fn compact_script() -> String {
    SCRIPT
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn compact_style() -> String {
    STYLE.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[sera_impl]
impl Chart {
    #[sera_doc(
        category = "chart_method",
        aliases("unified_hover", "x_unified", "hover_x_unified"),
        file = "charts/chart.md",
        en = "Replaces the per-point tooltip with one tooltip per x position: a hairline follows the pointer, snaps to the nearest x label and lists the value of every series there, sorted, with their total. Works on line, area and stacked area charts whose x axis runs edge to edge. The arrow keys move along the x axis when the chart has focus.",
        fr = "Remplace l'infobulle par point par une infobulle par position x : un trait suit le pointeur, se cale sur l'étiquette x la plus proche et liste la valeur de chaque série à cet endroit, triée, avec leur total. Fonctionne sur les courbes, les aires et les aires empilées dont l'axe x va d'un bord à l'autre. Les flèches du clavier parcourent l'axe x quand le graphique a le focus.",
        param(
            name = "x_labels",
            ty = "list[str]",
            en = "The x labels, one per point, in the chart's order.",
            fr = "Les étiquettes x, une par point, dans l'ordre du graphique."
        ),
        param(
            name = "series",
            ty = "list[list[float]]",
            en = "One list of values per series, each as long as x_labels, in the chart's series order.",
            fr = "Une liste de valeurs par série, chacune de la longueur de x_labels, dans l'ordre des séries du graphique."
        ),
        param(
            name = "names",
            ty = "list[str]",
            en = "Series names shown in the tooltip. Default: Series 1, Series 2, ...",
            fr = "Noms des séries affichés dans l'infobulle. Défaut : Series 1, Series 2, ..."
        ),
        param(
            name = "notes",
            ty = "list[str]",
            en = "Optional explanation shown under a series row, one per series; an empty string shows none. Default: [].",
            fr = "Explication facultative affichée sous la ligne d'une série, une par série ; une chaîne vide n'affiche rien. Défaut : []."
        ),
        param(
            name = "total",
            ty = "bool",
            en = "Show the sum of the series in the tooltip header. Default: True.",
            fr = "Affiche la somme des séries dans l'en-tête de l'infobulle. Défaut : True."
        ),
        param(
            name = "sort",
            ty = "str",
            en = "Row order: 'desc' (largest first), 'asc' or 'none' (series order). Default: 'desc'.",
            fr = "Ordre des lignes : 'desc' (la plus grande en premier), 'asc' ou 'none' (ordre des séries). Défaut : 'desc'."
        )
    )]
    #[sera_sig(
        x_labels,
        series,
        names = Vec::new(),
        notes = Vec::new(),
        total = true,
        sort = "desc"
    )]
    #[sera_audit(shows = "hover")]
    pub fn hover_unified(
        &self,
        x_labels: Vec<String>,
        series: Vec<Vec<f64>>,
        names: Vec<String>,
        notes: Vec<String>,
        total: bool,
        sort: &str,
    ) -> Chart {
        let payload = UnifiedHover::new(&x_labels, &series, &names, &notes, total, sort).json();

        let head = format!("<style data-sp-unified>{}</style></head>", compact_style());

        let body = format!(
            "<script>window.__sp_unified__={payload};\n{}</script></body>",
            compact_script()
        );

        let html = crate::html::hover::inject_before_head(&self.html, &head);

        self.propagate(crate::html::hover::inject_before_body(&html, &body))
    }
}

#[cfg(test)]
mod tests {
    use super::UnifiedHover;

    const PAGE: &str = "<html><head><title>t</title></head><body><svg data-sp=\"50,40,800,400\"></svg></body></html>";

    fn labels() -> Vec<String> {
        vec!["2026-01-01".to_string(), "2026-01-02".to_string()]
    }

    #[test]
    fn the_payload_names_every_series_and_keeps_gaps_as_null() {
        let x = labels();
        let values = vec![vec![1.0, f64::NAN], vec![3.0, 4.0]];
        let names = vec!["pip".to_string()];
        let notes = vec![String::new(), "no Python version".to_string()];

        let json = UnifiedHover::new(&x, &values, &names, &notes, true, "desc").json();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed["series"][0]["name"], "pip");
        assert_eq!(parsed["series"][1]["name"], "Series 2");
        assert!(parsed["series"][0]["values"][1].is_null());
        assert!(parsed["series"][0].get("note").is_none());
        assert_eq!(parsed["series"][1]["note"], "no Python version");
        assert_eq!(parsed["sort"], "desc");
    }

    #[test]
    fn a_label_cannot_close_the_script() {
        let x = vec!["</script><b>".to_string()];
        let values = vec![vec![1.0]];

        let json = UnifiedHover::new(&x, &values, &[], &[], false, "none").json();

        assert!(!json.contains("</script>"));
    }

    #[test]
    fn the_method_is_reachable_by_name_with_json_arguments() {
        let args = r#"{
            "x_labels": ["a", "b", "c"],
            "series": [[1, 2, 3], [4, 5, 6]],
            "names": ["one", "two"]
        }"#;

        let html = crate::bindings::method_registry::apply_by_name(PAGE, "hover_unified", args)
            .expect("hover_unified is registered");

        assert_eq!(html.matches("data-sp-unified").count(), 1);
        assert!(html.contains(r#""values":[4.0,5.0,6.0]"#));
        assert!(html.contains(r#""name":"two""#));
        assert!(html.find("data-sp-unified").unwrap() < html.find("</head>").unwrap());
        assert!(html.find("__sp_unified__").unwrap() < html.find("</body>").unwrap());
    }

    #[test]
    fn every_alias_reaches_the_method() {
        let args = r#"{"x_labels":["a","b"],"series":[[1,2]]}"#;

        for alias in ["unified_hover", "x_unified", "hover_x_unified"] {
            let html = crate::bindings::method_registry::apply_by_name(PAGE, alias, args);

            assert!(
                html.is_some_and(|h| h.contains("__sp_unified__")),
                "{alias}"
            );
        }
    }
}
