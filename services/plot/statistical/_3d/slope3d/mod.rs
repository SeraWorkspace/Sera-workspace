use crate::plot::statistical::_3d::budget::Budget;
use crate::plot::statistical::_3d::{render_blocks3d_view_html, BlockView};
use crate::plot::statistical::slope::layout3d;
use crate::plot::statistical::{SlopeConfig, SlopeVariant};
use crate::plot::{apply_bg3d, parse_all};

#[crate::chart_demo("labels=[\"A\",\"B\",\"C\",\"D\",\"E\"], left=[20,35,15,42,28], right=[35,28,40,55,22]")]
#[crate::params(paramsList["title","labels","left","right","left_label","right_label","variant","scene","orientation3d","theme","zone","max_points","bg_color","width","height","x_label","y_label","z_label"])]
#[crate::sera_alias("slope3d", "slope_3d", "slope3d_chart", "slope3d_family", "slopes3d")]
#[crate::sera_builder]
pub fn build_slope3d_chart(input: &str) -> String {
    let (title_s, a, o) = parse_all(input);
    let title = title_s.as_str();
    let labels = a.labels.unwrap_or_default();
    let values_left = a.left.unwrap_or_default();
    let values_right = a.right.unwrap_or_default();
    let ll = o.left_label.as_deref().unwrap_or("Before").to_string();
    let rl = o.right_label.as_deref().unwrap_or("After").to_string();
    let variant = SlopeVariant::from_str(o.variant.as_deref().unwrap_or("basic"));
    let cfg = SlopeConfig {
        variant,
        title,
        labels: &labels,
        values_left: &values_left,
        values_right: &values_right,
        left_label: &ll,
        right_label: &rl,
        ..SlopeConfig::default()
    };
    let env = o.scene.as_deref().unwrap_or("default");
    let bg_str = o.bg_str();
    let view = BlockView::new(layout3d::HEIGHT_RATIO, layout3d::COLORMAP).with_zone(o.zone.as_deref());
    let (blocks, names) = layout3d::layout_named(&cfg, &Budget::new(o.max_points));
    let html = render_blocks3d_view_html(
        title,
        &blocks,
        &view,
        (&o.xl(), &o.yl(), &o.zl()),
        &names,
        o.w(900),
        o.h(560),
        bg_str.as_deref(),
        env,
    );
    apply_bg3d(html, &o)
}

inventory::submit! {
    crate::plot::controller::plot_3d_controller::Plot3DTypeEntry {
        group: "statistical",
        id: 101,
        name: "slope_3d",
        renderer: crate::plot::controller::plot_3d_controller::noop_3d_renderer,
        positioner: crate::plot::controller::plot_3d_controller::noop_3d_positioner,
    }
}

#[cfg(test)]
mod tests {
    use super::build_slope3d_chart;
    use crate::plot::statistical::_3d::twin;
    use crate::plot::statistical::SlopeVariant;

    fn demos() -> twin::Demos {
        twin::variant_demos("statistical/slope/", SlopeVariant::keys_and_aliases(), SlopeVariant::default_key())
    }

    #[test]
    fn every_slope_variant_has_a_working_3d_counterpart() {
        twin::check_variants(build_slope3d_chart, &demos(), SlopeVariant::all().len());
    }

    #[test]
    fn every_3d_plane_applies_to_every_slope_variant() {
        twin::check_planes(build_slope3d_chart, &demos());
    }

    #[test]
    fn every_scene_applies_to_every_slope_variant() {
        twin::check_scenes(build_slope3d_chart, &demos());
    }

    #[test]
    fn every_chart_theme_styles_every_slope_variant() {
        twin::check_themes(build_slope3d_chart, &demos());
    }

    #[test]
    fn the_registry_exposes_the_slope_variants_and_the_view_axes() {
        twin::check_axes("slope3d", SlopeVariant::all().len());
    }

    #[test]
    fn every_slope_variant_honours_an_explicit_zone() {
        twin::check_zone(build_slope3d_chart, &demos());
    }

    #[test]
    fn every_slope_variant_survives_empty_single_and_extreme_inputs() {
        twin::check_robust(build_slope3d_chart, &demos());
    }

    #[test]
    fn every_slope_variant_stays_within_the_block_budget_on_big_data() {
        twin::check_big(build_slope3d_chart, &demos(), 2000);
    }

    #[test]
    fn label_names_reach_the_tooltip_names() {
        let html = build_slope3d_chart(r#"{"title":"t","labels":["Atlas"],"left":[1],"right":[2]}"#);
        assert!(html.contains("'Atlas'"));
    }

    #[test]
    #[ignore]
    fn write_preview_assets() {
        twin::write_previews("slope3d", build_slope3d_chart, &demos(), SlopeVariant::default_key());
    }
}
