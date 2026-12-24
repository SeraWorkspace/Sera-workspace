#[cfg(feature = "resvg")]
pub(crate) fn rasterize_svg_to_png_file(svg: &str, path: &str, scale: f64) -> Result<(), String> {
    use resvg::{tiny_skia, usvg};
    use std::sync::{Arc, OnceLock};

    fn shared_fontdb() -> Arc<usvg::fontdb::Database> {
        static FONTDB: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();
        FONTDB
            .get_or_init(|| {
                let mut db = usvg::fontdb::Database::new();
                db.load_system_fonts();
                Arc::new(db)
            })
            .clone()
    }

    let opts = usvg::Options { fontdb: shared_fontdb(), ..usvg::Options::default() };
    let tree = usvg::Tree::from_str(svg, &opts).map_err(|e| format!("chart SVG failed to parse: {e}"))?;
    let size = tree.size();
    const MARGIN: f32 = 16.0;
    let scale = scale.max(0.01) as f32;
    let pad = MARGIN * scale;
    let width = (size.width() * scale + 2.0 * pad).round().max(1.0) as u32;
    let height = (size.height() * scale + 2.0 * pad).round().max(1.0) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(width, height).ok_or_else(|| "invalid chart pixmap size".to_string())?;
    pixmap.fill(tiny_skia::Color::WHITE);
    resvg::render(&tree, tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, pad, pad), &mut pixmap.as_mut());
    pixmap.save_png(path).map_err(|e| format!("failed to write PNG: {e}"))
}

#[cfg(not(feature = "resvg"))]
pub(crate) fn rasterize_svg_to_png_file(_svg: &str, _path: &str, _scale: f64) -> Result<(), String> {
    Err("PNG export requires seraplot to be built with the 'resvg' feature".to_string())
}
