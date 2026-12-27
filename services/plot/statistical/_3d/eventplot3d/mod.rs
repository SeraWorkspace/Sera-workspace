use crate::plot::statistical::_3d::budget::Budget;
use crate::plot::statistical::_3d::{render_blocks3d_view_html, BlockView};
use crate::plot::statistical::eventplot::layout3d;
use crate::plot::statistical::{EventplotConfig, EventplotVariant};
use crate::plot::{apply_bg3d, parse_all};

#[crate::chart_demo("x=[1,2,2.5,4,5,5.5,6,2,3,7], categories=[\"A\",\"A\",\"A\",\"A\",\"A\",\"B\",\"B\",\"B\",\"B\",\"B\"]")]
#[crate::params(paramsList["title","x","categories","variant","scene","orientation3d","theme","zone","max_points","bg_color","width","height","x_label","y_label","z_label"])]
#[crate::sera_alias("eventplot3d", "eventplot_3d", "eventplot3d_chart", "eventplot3d_family", "eventplots3d")]
#[crate::sera_builder]
pub fn build_eventplot3d_chart(input: &str) -> String {
    let (title_s, a, o) = parse_all(input);
    let title = title_s.as_str();
    let x_values = a.x.unwrap_or_default();
    let categories = a.categories.unwrap_or_default();
    let variant = EventplotVariant::from_str(o.variant.as_deref().unwrap_or("basic"));
    let cfg = EventplotConfig { variant, title, x_values: &x_values, categories: &categories, ..EventplotConfig::default() };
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
        id: 105,
        name: "eventplot_3d",
        renderer: crate::plot::controller::plot_3d_controller::noop_3d_renderer,
        positioner: crate::plot::controller::plot_3d_controller::noop_3d_positioner,
    }
}

#[cfg(test)]
mod tests {
    use super::build_eventplot3d_chart;
    use crate::plot::statistical::_3d::twin;
    use crate::plot::statistical::EventplotVariant;

    fn demos() -> twin::Demos {
        twin::variant_demos("statistical/eventplot/", EventplotVariant::keys_and_aliases(), EventplotVariant::default_key())
    }

    #[test]
    fn every_eventplot_variant_has_a_working_3d_counterpart() {
        twin::check_variants(build_eventplot3d_chart, &demos(), EventplotVariant::all().len());
    }

    #[test]
    fn every_3d_plane_applies_to_every_eventplot_variant() {
        twin::check_planes(build_eventplot3d_chart, &demos());
    }

    #[test]
    fn every_scene_applies_to_every_eventplot_variant() {
        twin::check_scenes(build_eventplot3d_chart, &demos());
    }

    #[test]
    fn every_chart_theme_styles_every_eventplot_variant() {
        twin::check_themes(build_eventplot3d_chart, &demos());
    }

    #[test]
    fn the_registry_exposes_the_eventplot_variants_and_the_view_axes() {
        twin::check_axes("eventplot3d", EventplotVariant::all().len());
    }

    #[test]
    fn every_eventplot_variant_honours_an_explicit_zone() {
        twin::check_zone(build_eventplot3d_chart, &demos());
    }

    #[test]
    fn every_eventplot_variant_survives_empty_single_and_extreme_inputs() {
        twin::check_robust(build_eventplot3d_chart, &demos());
    }

    #[test]
    fn every_eventplot_variant_stays_within_the_block_budget_on_big_data() {
        twin::check_big(build_eventplot3d_chart, &demos(), 2000);
    }

    #[test]
    fn category_labels_reach_the_tooltip_names() {
        let html = build_eventplot3d_chart(r#"{"title":"t","categories":["Atlas","Nova"],"x":[1,2]}"#);
        assert!(html.contains("'Atlas'") && html.contains("'Nova'"));
    }

    #[test]
    #[ignore]
    fn write_preview_assets() {
        twin::write_previews("eventplot3d", build_eventplot3d_chart, &demos(), EventplotVariant::default_key());
    }
}
