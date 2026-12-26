use crate::Chart;
use seraplot_macros::sera_impl;

const SCRIPT: &str = include_str!("assets/nice_y_axis.js");

fn step_json(step: Option<f64>) -> String {
    step.filter(|s| s.is_finite() && *s > 0.0)
        .map(|s| s.to_string())
        .unwrap_or_else(|| "null".to_string())
}

fn compact_script() -> String {
    SCRIPT
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn apply_nice_y_axis(html: &str, step: Option<f64>) -> String {
    let config = format!("window.__sp_nice_y__={{step:{}}};", step_json(step));

    let snippet = format!("<script>{config}\n{}</script></body>", compact_script());

    crate::html::hover::inject_before_body(html, &snippet)
}

#[sera_impl]
impl Chart {
    #[sera_doc(
        category = "chart_method",
        aliases("round_y_ticks", "y_ticks_nice", "format_y_axis"),
        file = "charts/chart.md",
        en = "Replaces the y-axis ticks of a numeric axis with round values (multiples of step, \
              or of an automatic 1-2-5 step), each placed at its true position, and moves the \
              horizontal grid lines with them. Category axes are left unchanged.",
        fr = "Remplace les graduations d'un axe y numérique par des valeurs rondes (multiples de \
              step, ou d'un pas automatique 1-2-5), chacune placée à sa vraie position, et \
              déplace avec elles les lignes horizontales de la grille. Les axes de catégories \
              restent inchangés.",
        param(
            name = "step",
            ty = "float | None",
            en = "Interval between two ticks. None picks a 1-2-5 step for about the same \
                  number of ticks. Default: None.",
            fr = "Intervalle entre deux graduations. None choisit un pas 1-2-5 pour à peu près \
                  le même nombre de graduations. Défaut : None."
        )
    )]
    #[sera_sig(step = None)]
    #[sera_audit(on = "y_ticks")]
    pub fn nice_y_axis(&self, step: Option<f64>) -> Chart {
        self.propagate(apply_nice_y_axis(&self.html, step))
    }
}

#[cfg(test)]
mod tests {
    use super::{apply_nice_y_axis, SCRIPT};

    const PAGE: &str = "<html><head></head><body><svg></svg></body></html>";

    #[test]
    fn the_step_is_passed_through_or_left_to_the_script() {
        assert!(apply_nice_y_axis(PAGE, Some(200.0)).contains("window.__sp_nice_y__={step:200};"));
        assert!(apply_nice_y_axis(PAGE, Some(-2.0)).contains("{step:null}"));
        assert!(apply_nice_y_axis(PAGE, None).contains("{step:null}"));
    }

    #[test]
    fn category_axes_are_left_alone_before_any_tick_moves() {
        let guard = SCRIPT.find("isNaN(val(t))").expect("category guard");

        assert!(guard < SCRIPT.find("var step").unwrap());
    }

    #[test]
    fn ticks_and_grid_lines_follow_the_existing_linear_scale() {
        assert!(SCRIPT.contains("ya + (v - va) * (yb - ya) / (vb - va)"));
        assert!(SCRIPT.contains("l.setAttribute(\"y1\", y)"));
        assert!(SCRIPT.contains("t.setAttribute(\"y\", py(v).toFixed(1))"));
    }

    #[test]
    fn the_method_and_its_aliases_are_reachable_by_name() {
        for name in ["nice_y_axis", "round_y_ticks", "y_ticks_nice", "format_y_axis"] {
            let html = crate::bindings::method_registry::apply_by_name(PAGE, name, r#"{"step":5}"#);

            assert!(
                html.is_some_and(|h| h.contains("__sp_nice_y__={step:5}")),
                "{name}"
            );
        }
    }
}
