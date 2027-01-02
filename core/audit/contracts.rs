pub struct Contract {
    pub id: &'static str,
    pub builder: &'static str,
    pub kwargs: &'static str,
    pub check: fn(&str) -> Result<(), String>,
}

inventory::collect!(Contract);

pub fn contracts() -> Vec<&'static Contract> {
    let mut all: Vec<&'static Contract> = inventory::iter::<Contract>().collect();
    all.sort_by_key(|c| c.id);
    all
}

pub fn run(contract: &Contract) -> Result<(), String> {
    let entry = crate::bindings::fn_registry::find(contract.builder)
        .ok_or_else(|| format!("builder `{}` is not registered", contract.builder))?;
    let html = crate::bindings::fn_registry::invoke(entry, contract.kwargs);
    if html.trim().is_empty() {
        return Err("empty output".to_string());
    }
    (contract.check)(&html)
}

pub fn expect(html: &str, needle: &str) -> Result<(), String> {
    match html.contains(needle) {
        true => Ok(()),
        false => Err(format!("expected `{needle}` in the output")),
    }
}

pub fn reject(html: &str, needle: &str) -> Result<(), String> {
    match html.contains(needle) {
        true => Err(format!("unexpected `{needle}` in the output")),
        false => Ok(()),
    }
}

macro_rules! contract {
    ($id:literal, $builder:literal, $kwargs:expr, $check:expr) => {
        inventory::submit! {
            Contract { id: $id, builder: $builder, kwargs: $kwargs, check: $check }
        }
    };
}

contract!("heatmap/value_decimals", "build_heatmap",
    concat!(r#"{"labels":["a","b"],"col_labels":["x","y"],"values":[1.25,2.5,3.75,5],"#, r#""show_values":true,"value_decimals":0,"width":900,"height":600}"#),
    |html| expect(html, ">4</text>").and_then(|_| reject(html, ">3.75</text>")));
contract!("heatmap/border_color", "build_heatmap",
    concat!(r#"{"labels":["a","b"],"col_labels":["x","y"],"values":[1,2,3,4],"#, r##""border_color":"#123456"}"##),
    |html| expect(html, "stroke=\"#123456\""));
contract!("heatmap/zmin_zmax", "build_heatmap",
    concat!(r#"{"labels":["a","b"],"col_labels":["x","y"],"values":[0.2,0.4,0.6,0.8],"#, r#""zmin":0,"zmax":10}"#),
    |html| expect(html, ">10.00</text>"));
contract!("heatmap/correlation_colors", "build_heatmap",
    concat!(r#"{"labels":["a","b"],"col_labels":["x","y"],"values":[-1,0,0.5,1],"variant":"correlation","#, r##""color_low":"#0000ff","color_mid":"#ffffff","color_high":"#ff0000","zmin":-1,"zmax":1}"##),
    |html| expect(html, "fill=\"#ff0000\""));
contract!("heatmap/palette_bins", "build_heatmap",
    concat!(r#"{"labels":["a","b","c"],"col_labels":["x","y","z"],"values":[-0.8,0.1,0.5,0.2,1.0,-0.3,0.6,-0.1,0.9],"#, r#""palette":[0,16777215],"bins":3,"show_values":false}"#),
    |html| expect(html, "fill=\"#808080\""));
contract!("heatmap/sp_bg", "build_heatmap", concat!("{", r#""labels":["a","b"],"col_labels":["x","y"],"values":[1,2,3,4]"#, "}"),
    |html| expect(html, "<rect class=\"sp-bg\""));
contract!("heatmap/no_legend", "build_heatmap",
    concat!(r#"{"labels":["a","b"],"col_labels":["x","y"],"values":[1,2,3,4],"#, r#""no_legend":true}"#),
    |html| expect(html, "class=\"sp-leg-grp sp-cbar\"").and_then(|_| expect(html, "g.sp-leg-grp{display:none")));
contract!("bullet/minimal_palette", "build_bullet",
    r#"{"labels":["A"],"values":[40],"targets":[50],"max_vals":[100],"variant":"minimal","palette":[16711680]}"#,
    |html| expect(html, "fill=\"#ff0000\"").and_then(|_| reject(html, "stroke=\"#e2e8f0\"")));
contract!("bullet/progress_palette", "build_bullet",
    r#"{"labels":["A"],"values":[40],"targets":[50],"max_vals":[100],"variant":"progress","palette":[16711680,65280]}"#,
    |html| expect(html, "stop-color=\"#ff0000\"").and_then(|_| expect(html, "stop-color=\"#00ff00\"")));
contract!("bubble_map/proportional_latlon", "build_bubble_map",
    r#"{"labels":["Paris","Tokyo"],"values":[10,30],"lats":[48.85,35.68],"lons":[2.35,139.69],"variant":"proportional"}"#,
    |html| expect(html, ">Tokyo</text>"));
contract!("choropleth/light_land", "build_choropleth", r#"{"labels":["FR","DE"],"values":[1,2]}"#,
    |html| reject(html, "fill=\"#1a1a2e\"").and_then(|_| reject(html, "fill=\"#151b23\"")));
contract!("joint/named_preset", "build_joint",
    r#"{"x":[1.2,2.4,2.1,3.6,3.1,3.9,4.2,4.6],"y":[1.1,2.3,3.2,2.4,3.6,4.1,3.3,4.7],"variant":"hexbin_kde"}"#,
    |html| expect(html, "<iframe"));

contract!("roc/pos_label", "build_roc",
    r#"{"y_true":["ham","spam","ham","spam"],"y_score":[0.9,0.2,0.8,0.1],"pos_label":"ham","width":900,"height":600}"#,
    |html| expect(html, "AUC 1.00"));
contract!("scatter/volcano_x_threshold", "build_scatter_chart",
    r#"{"x":[-2,2,3],"y":[0.001,0.001,0.001],"variant":"volcano","x_threshold":2.5}"#,
    |html| expect(html, "Higher (1)"));
contract!("scatter/volcano_p_threshold", "build_scatter_chart",
    r#"{"x":[-2,2,3],"y":[0.001,0.02,0.04],"variant":"volcano","p_threshold":0.03}"#,
    |html| expect(html, "Higher (1)"));
contract!("scatter/volcano_p_adjust", "build_scatter_chart",
    r#"{"x":[2,2,2],"y":[0.01,0.04,0.9],"variant":"volcano","p_adjust":"bh"}"#,
    |html| expect(html, "-log10(adjusted p)"));
contract!("scatter/manhattan_p_suggestive", "build_scatter_chart",
    r#"{"x":[1,2],"y":[0.01,1e-9],"variant":"manhattan","p_suggestive":0.0001}"#,
    |html| expect(html, "p 1e-4"));
contract!("line/survival_confidence", "build_line",
    r#"{"x":[1,2,3],"y":[1,0,1],"variant":"survival","confidence":0.9}"#,
    |html| expect(html, "90% log-log interval"));
contract!("line/survival_color_groups", "build_line",
    r#"{"x":[1,2,3,4],"y":[1,1,1,1],"color_groups":["a","b","a","b"],"variant":"survival"}"#,
    |html| expect(html, "Log-rank test"));
contract!("forest/log_scale", "build_forest",
    r#"{"values":[0.5,2],"error_low":[0.2,0.8],"error_high":[0.3,1],"log_scale":true}"#,
    |html| expect(html, "Ratio (log scale)"));
contract!("forest/pooling", "build_forest",
    r#"{"values":[0.5,2],"error_low":[0.2,0.8],"variant":"summary","pooling":"fixed"}"#,
    |html| expect(html, ">Fixed effect</text>").and_then(|_| reject(html, ">Random effects</text>")));
contract!("forest/confidence", "build_forest",
    r#"{"values":[0.5,2],"error_low":[0.2,0.8],"confidence":0.99}"#,
    |html| expect(html, "Estimate [99% CI]"));
contract!("forest/reference", "build_forest",
    r#"{"values":[5],"error_low":[0.5],"reference":25}"#,
    |html| expect(html, ">25</text>"));
contract!("forest/left_right_label", "build_forest",
    r#"{"values":[0.5],"error_low":[0.2],"left_label":"Better","right_label":"Worse"}"#,
    |html| expect(html, "← Better").and_then(|_| expect(html, "Worse →")));
