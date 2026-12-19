use super::config::ScatterTernaryConfig;

#[crate::chart_demo(
    "x=[0.62,0.5,0.34,0.26,0.32,0.48], y=[0.22,0.36,0.42,0.3,0.16,0.12], z=[0.16,0.14,0.24,0.44,0.52,0.4], labels=[\"Clay\",\"Clay loam\",\"Silty clay\",\"Silt\",\"Sandy loam\",\"Sandy clay\"]"
)]

pub fn render(cfg: &ScatterTernaryConfig) -> String {
    super::lines::trace(cfg, true)
}
