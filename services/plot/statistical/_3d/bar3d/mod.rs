use super::budget::{self, Budget};
use super::zone::{self, Fit};
use crate::plot::statistical::bar::{fit_3d, height_ratio_3d, layout_3d, Bar3DBlock, BarConfig};

pub fn render_bar3d_blocks_html(
    title: &str,
    cfg: &BarConfig,
    axis_labels: (&str, &str, &str),
    color_labels: &[String],
    w: i32,
    h: i32,
    bg_color: Option<&str>,
    scene: &str,
    zone: Option<&[f64]>,
    budget: &Budget,
) -> String {
    let view = BlockView::new(height_ratio_3d(cfg.variant), "").with_zone(zone).with_fit(fit_3d(cfg.variant));
    render_blocks3d_view_html(title, &layout_3d(cfg, budget), &view, axis_labels, color_labels, w, h, bg_color, scene)
}

pub struct BlockView<'a> {
    pub height_ratio: f64,
    pub cmap: &'a str,
    pub zone: Option<[f64; 3]>,
    pub fit: Fit,
}

impl<'a> BlockView<'a> {
    pub fn new(height_ratio: f64, cmap: &'a str) -> Self {
        Self { height_ratio, cmap, zone: None, fit: Fit::Uniform }
    }

    pub fn with_zone(mut self, proportions: Option<&[f64]>) -> Self {
        self.zone = proportions.and_then(|p| <[f64; 3]>::try_from(p).ok());
        self
    }

    pub fn with_fit(mut self, fit: Fit) -> Self {
        self.fit = fit;
        self
    }
}

impl Default for BlockView<'_> {
    fn default() -> Self {
        Self::new(1.0, "")
    }
}

pub fn render_blocks3d_html(
    title: &str,
    blocks: &[Bar3DBlock],
    axis_labels: (&str, &str, &str),
    color_labels: &[String],
    w: i32,
    h: i32,
    bg_color: Option<&str>,
    scene: &str,
) -> String {
    render_blocks3d_view_html(title, blocks, &BlockView::default(), axis_labels, color_labels, w, h, bg_color, scene)
}

fn column(blocks: &[Bar3DBlock], value: impl Fn(&Bar3DBlock) -> String) -> String {
    blocks.iter().map(value).collect::<Vec<_>>().join(",")
}

fn block_script(blocks: &[Bar3DBlock], view: &BlockView) -> String {
    crate::html::marks::drew(blocks.len());

    let coords = |pick: fn(&Bar3DBlock) -> f64| column(blocks, move |b| format!("{:.4}", pick(b)));
    let mut js = format!(
        "var BN={},BX=[{}],BY=[{}],BZ0=[{}],BZ1=[{}],BHW=[{}],BHD=[{}],BCI=[{}]",
        blocks.len(),
        coords(|b| b.cx),
        coords(|b| b.cy),
        coords(|b| b.z0),
        coords(|b| b.z1),
        coords(|b| b.hw),
        coords(|b| b.hd),
        column(blocks, |b| b.ci.to_string()),
    );
    if blocks.iter().any(|b| b.tone.is_some()) {
        js.push_str(&format!(",BCT=[{}]", column(blocks, |b| format!("{:.4}", b.tone.unwrap_or(-1.0)))));
    }
    if blocks.iter().any(|b| b.end.is_some()) {
        let ends = |pick: fn((f64, f64)) -> f64, own: fn(&Bar3DBlock) -> f64| {
            column(blocks, move |b| format!("{:.4}", b.end.map(pick).unwrap_or_else(|| own(b))))
        };
        js.push_str(&format!(",BEZ0=[{}],BEZ1=[{}]", ends(|e| e.0, |b| b.z0), ends(|e| e.1, |b| b.z1)));
    }
    js.push_str(&format!(";var BFIT={};", zone::fit(blocks, view.height_ratio, view.zone, view.fit).to_js()));
    if !view.cmap.is_empty() {
        js.push_str(&format!("CMAP='{}';", view.cmap));
    }
    js
}

pub fn render_blocks3d_view_html(
    title: &str,
    blocks: &[Bar3DBlock],
    view: &BlockView,
    axis_labels: (&str, &str, &str),
    color_labels: &[String],
    w: i32,
    h: i32,
    bg_color: Option<&str>,
    scene: &str,
) -> String {
    let kept = budget::thin(budget::sound(blocks), budget::HARD_BLOCKS);
    crate::html::js_3d::render_3d_html_impl(
        1,
        title,
        &[0.0],
        &[0.0],
        &[0.0],
        axis_labels,
        &[],
        color_labels,
        w,
        h,
        bg_color,
        scene,
        block_script(&kept, view).as_bytes(),
    )
}

fn js_str_escape(out: &mut String, s: &str) {
    for ch in s.chars() {
        match ch {
            '\'' => out.push_str("\\'"),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_blocks3d_view_html_labeled(
    title: &str,
    blocks: &[Bar3DBlock],
    names: &[String],
    view: &BlockView,
    axis_labels: (&str, &str, &str),
    color_labels: &[String],
    w: i32,
    h: i32,
    bg_color: Option<&str>,
    scene: &str,
) -> String {
    let kept = budget::thin(blocks.to_vec(), budget::HARD_BLOCKS);
    let mut extra = block_script(&kept, view);
    if names.len() == blocks.len() && kept.len() == blocks.len() {
        extra.push_str("var NM=[");
        for (i, name) in names.iter().enumerate() {
            if i > 0 {
                extra.push(',');
            }
            extra.push('\'');
            js_str_escape(&mut extra, name);
            extra.push('\'');
        }
        extra.push_str("];var ALWAYSLABEL=true;");
    }
    crate::html::js_3d::render_3d_html_impl(1, title, &[0.0], &[0.0], &[0.0], axis_labels, &[], color_labels, w, h, bg_color, scene, extra.as_bytes())
}

#[allow(clippy::too_many_arguments)]
pub fn render_blocks3d_view_html_tipped(
    title: &str,
    blocks: &[Bar3DBlock],
    tip_count: usize,
    trend: &[f64],
    block_opacity: Option<f64>,
    view: &BlockView,
    axis_labels: (&str, &str, &str),
    color_labels: &[String],
    w: i32,
    h: i32,
    bg_color: Option<&str>,
    scene: &str,
) -> String {
    let kept = budget::thin(blocks.to_vec(), budget::HARD_BLOCKS);
    let mut extra = block_script(&kept, view);
    if tip_count > 0 && kept.len() == blocks.len() {
        extra.push_str(&format!("var ARTIP={tip_count};"));
    }
    if !trend.is_empty() && kept.len() == blocks.len() {
        let trend_js = trend.iter().map(|v| format!("{v:.4}")).collect::<Vec<_>>().join(",");
        extra.push_str(&format!("var TRKZ=[{trend_js}];"));
    }
    if let Some(op) = block_opacity {
        extra.push_str(&format!("var BOP={op:.4};"));
    }
    crate::html::js_3d::render_3d_html_impl(1, title, &[0.0], &[0.0], &[0.0], axis_labels, &[], color_labels, w, h, bg_color, scene, extra.as_bytes())
}

fn zoom_groups_script(kept: &[Bar3DBlock], blocks: &[Bar3DBlock], groups: &[Vec<u32>]) -> String {
    if groups.is_empty() || kept.len() != blocks.len() {
        return String::new();
    }
    let body = groups
        .iter()
        .map(|g| format!("[{}]", g.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")))
        .collect::<Vec<_>>()
        .join(",");
    format!(";var ZKIDS=[{body}]")
}

#[allow(clippy::too_many_arguments)]
pub fn render_blocks3d_view_html_zoomable(
    title: &str,
    blocks: &[Bar3DBlock],
    view: &BlockView,
    axis_labels: (&str, &str, &str),
    color_labels: &[String],
    w: i32,
    h: i32,
    bg_color: Option<&str>,
    scene: &str,
    zoom_groups: &[Vec<u32>],
) -> String {
    let kept = budget::thin(budget::sound(blocks), budget::HARD_BLOCKS);
    let mut script = block_script(&kept, view);
    script.push_str(&zoom_groups_script(&kept, blocks, zoom_groups));
    crate::html::js_3d::render_3d_html_impl(
        1,
        title,
        &[0.0],
        &[0.0],
        &[0.0],
        axis_labels,
        &[],
        color_labels,
        w,
        h,
        bg_color,
        scene,
        script.as_bytes(),
    )
}

#[cfg(test)]
mod tests {
    use crate::plot::build_bar3d_chart;
    use crate::plot::statistical::_3d::twin;
    use crate::plot::statistical::BarVariant;

    fn demos() -> twin::Demos {
        twin::variant_demos("statistical/bar/", BarVariant::keys_and_aliases(), BarVariant::default_key())
    }

    #[test]
    fn every_bar_variant_has_a_working_3d_counterpart() {
        twin::check_variants(build_bar3d_chart, &demos(), BarVariant::all().len());
    }

    #[test]
    fn every_3d_plane_applies_to_every_bar_variant() {
        twin::check_planes(build_bar3d_chart, &demos());
    }

    #[test]
    fn every_scene_applies_to_every_bar_variant() {
        twin::check_scenes(build_bar3d_chart, &demos());
    }

    #[test]
    fn every_chart_theme_styles_every_bar_variant() {
        twin::check_themes(build_bar3d_chart, &demos());
    }

    #[test]
    fn the_registry_exposes_scene_plane_and_theme_axes_on_the_twin_family() {
        twin::check_axes("bar_3d", BarVariant::all().len());
    }

    #[test]
    fn sort_order_reorders_the_columns_like_the_2d_chart() {
        use crate::plot::statistical::_3d::budget::Budget;
        use crate::plot::statistical::bar::{layout_3d, BarConfig};
        let labels: Vec<String> = ["A", "B", "C", "D"].iter().map(|s| s.to_string()).collect();
        let values = [10.0, 40.0, 20.0, 30.0];
        for (order, expected) in [
            ("none", vec![10.0, 40.0, 20.0, 30.0]),
            ("desc", vec![40.0, 30.0, 20.0, 10.0]),
            ("asc", vec![10.0, 20.0, 30.0, 40.0]),
        ] {
            let cfg = BarConfig {
                labels: &labels,
                values: &values,
                sort_order: order,
                ..BarConfig::default()
            };
            let tops: Vec<f64> = layout_3d(&cfg, &Budget::default()).iter().map(|b| b.z1).collect();
            assert_eq!(tops, expected, "sort_order={order}");
        }
    }

    #[test]
    fn the_public_builder_forwards_sort_order_to_single_series_variants() {
        let json = r#"{"title":"t","labels":["A","B","C","D"],"values":[10,40,20,30],"sort_order":"desc"}"#;
        let html = build_bar3d_chart(json);
        assert!(
            html.contains("BZ1=[40.0000,30.0000,20.0000,10.0000]"),
            "desc order must reach the block heights"
        );
    }

    #[test]
    fn every_bar_variant_honours_an_explicit_zone() {
        twin::check_zone(build_bar3d_chart, &demos());
    }

    #[test]
    fn every_bar_variant_survives_empty_single_and_extreme_inputs() {
        twin::check_robust(build_bar3d_chart, &demos());
    }

    #[test]
    fn every_bar_variant_stays_within_the_block_budget_on_big_data() {
        twin::check_big(build_bar3d_chart, &demos(), 2000);
    }

    #[test]
    #[ignore]
    fn write_preview_assets() {
        twin::write_previews("bar3d", build_bar3d_chart, &demos(), BarVariant::default_key());
    }
}
