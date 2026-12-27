use super::budget::{self, Budget};
use super::zone::{self, Fit, Zone};
use crate::plot::scene3d::Scene3DVariant;
use crate::plot::stage::{Landscape, Solids, Stage, Staged, Towers, Trend};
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

pub struct BlockScene<'a> {
    title: &'a str,
    blocks: Vec<Bar3DBlock>,
    zone: Zone,
    ramp: &'a str,
    axes: (&'a str, &'a str, &'a str),
    size: (i32, i32),
    series: &'a [String],
    frame: Option<&'a str>,
    scene: Scene3DVariant,
    names: &'a [String],
    tips: usize,
    trend: &'a [f64],
    opacity: Option<f64>,
}

impl<'a> BlockScene<'a> {
    pub fn new(
        title: &'a str,
        blocks: Vec<Bar3DBlock>,
        view: &BlockView<'a>,
        axes: (&'a str, &'a str, &'a str),
        size: (i32, i32),
    ) -> Self {
        Self {
            title,
            zone: zone::fit(&blocks, view.height_ratio, view.zone, view.fit),
            blocks,
            ramp: view.cmap,
            axes,
            size,
            series: &[],
            frame: None,
            scene: Scene3DVariant::Default,
            names: &[],
            tips: 0,
            trend: &[],
            opacity: None,
        }
    }

    pub fn with_look(mut self, series: &'a [String], frame: Option<&'a str>, scene: &str) -> Self {
        self.series = series;
        self.frame = frame;
        self.scene = Scene3DVariant::from_str(scene);
        self
    }

    pub fn with_names(mut self, names: &'a [String]) -> Self {
        if names.len() == self.blocks.len() {
            self.names = names;
        }

        self
    }

    pub fn with_tips(mut self, drawn: usize, tips: usize) -> Self {
        if drawn == self.blocks.len() {
            self.tips = tips;
        }

        self
    }

    pub fn with_trend(mut self, drawn: usize, trend: &'a [f64]) -> Self {
        if drawn == self.blocks.len() {
            self.trend = trend;
        }

        self
    }

    pub fn with_opacity(mut self, opacity: Option<f64>) -> Self {
        self.opacity = opacity;
        self
    }

    fn solids(&self) -> Solids<'_> {
        Solids::new(&self.blocks)
            .with_names(self.names)
            .with_tips(self.tips)
            .with_opacity(self.opacity)
    }
}

impl Staged for BlockScene<'_> {
    fn stage(&self) -> Stage<'_> {
        let stage = Stage::new(self.title, self.axes, self.size)
            .with_series(self.series)
            .with_frame(self.frame)
            .with_scene(self.scene)
            .with_ramp(self.ramp);

        if let Some(land) = Landscape::of(self.scene, &self.blocks, &self.zone.extents) {
            return stage.with_mark(Towers(land));
        }

        let stage = stage.with_zone(Some(self.zone)).with_mark(self.solids());

        match self.trend {
            [] => stage,
            trend => stage.with_mark(Trend(&self.blocks, trend)),
        }
    }
}

#[allow(clippy::too_many_arguments)]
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
    let blocks = budget::thin(budget::sound(blocks), budget::HARD_BLOCKS);

    BlockScene::new(title, blocks, view, axis_labels, (w, h))
        .with_look(color_labels, bg_color, scene)
        .page()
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
    let blocks = budget::thin(blocks.to_vec(), budget::HARD_BLOCKS);

    BlockScene::new(title, blocks, view, axis_labels, (w, h))
        .with_look(color_labels, bg_color, scene)
        .with_names(names)
        .page()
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
    let drawn = blocks.len();
    let blocks = budget::thin(blocks.to_vec(), budget::HARD_BLOCKS);

    BlockScene::new(title, blocks, view, axis_labels, (w, h))
        .with_look(color_labels, bg_color, scene)
        .with_tips(drawn, tip_count)
        .with_trend(drawn, trend)
        .with_opacity(block_opacity)
        .page()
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
            html.contains("high:[40,30,20,10]"),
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
