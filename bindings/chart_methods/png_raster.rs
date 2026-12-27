#[cfg(feature = "resvg")]
mod native {
    use resvg::tiny_skia::{Color, Pixmap, Transform};
    use resvg::usvg::Tree;

    use crate::core::fonts;

    const MARGIN: f32 = 16.0;
    const MIN_SCALE: f64 = 0.01;
    const MAX_PIXELS: f64 = 400_000_000.0;

    struct Frame {
        scale: f32,
        width: u32,
        height: u32,
    }

    impl Frame {
        fn new(tree: &Tree, scale: f64) -> Result<Frame, String> {
            if !scale.is_finite() {
                return Err(format!("the scale of a PNG is a number above 0, not {scale}"));
            }

            let scale = scale.max(MIN_SCALE) as f32;
            let side = |length: f32| ((length + 2.0 * MARGIN) * scale).round().max(1.0);

            let width = side(tree.size().width());
            let height = side(tree.size().height());

            if width as f64 * height as f64 > MAX_PIXELS {
                return Err(format!(
                    "a {width} x {height} PNG is too large, the limit is {} million pixels: \
                     use a scale below {scale} or export_svg()",
                    MAX_PIXELS / 1e6
                ));
            }

            Ok(Frame { scale, width: width as u32, height: height as u32 })
        }

        fn placement(&self) -> Transform {
            let margin = MARGIN * self.scale;

            Transform::from_row(self.scale, 0.0, 0.0, self.scale, margin, margin)
        }
    }

    pub(crate) fn encode(svg: &str, scale: f64) -> Result<Vec<u8>, String> {
        let tree = Tree::from_str(svg, &fonts::png::options())
            .map_err(|e| format!("chart SVG failed to parse: {e}"))?;

        let frame = Frame::new(&tree, scale)?;

        let mut pixmap = Pixmap::new(frame.width, frame.height).ok_or_else(|| {
            format!("a {} x {} PNG does not fit in memory", frame.width, frame.height)
        })?;

        pixmap.fill(Color::WHITE);
        resvg::render(&tree, frame.placement(), &mut pixmap.as_mut());

        pixmap.encode_png().map_err(|e| format!("failed to encode the PNG: {e}"))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const SVG: &str = concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"50\">",
            "<rect width=\"100\" height=\"50\" fill=\"#ff0000\"/></svg>",
        );

        fn size(png: &[u8]) -> (u32, u32) {
            let image = Pixmap::decode_png(png).unwrap();

            (image.width(), image.height())
        }

        #[test]
        fn the_scale_multiplies_the_chart_and_its_margin() {
            assert_eq!(size(&encode(SVG, 1.0).unwrap()), (132, 82));
            assert_eq!(size(&encode(SVG, 2.0).unwrap()), (264, 164));
        }

        #[test]
        fn a_png_past_the_limit_is_refused_with_its_size() {
            let error = encode(SVG, 1000.0).unwrap_err();

            assert!(error.contains("132000 x 82000"), "{error}");
            assert!(error.contains("export_svg()"), "{error}");
        }

        #[test]
        fn a_scale_that_is_not_a_number_is_refused() {
            assert!(encode(SVG, f64::NAN).is_err());
            assert!(encode(SVG, f64::INFINITY).is_err());
        }
    }
}

#[cfg(feature = "resvg")]
pub(crate) use native::encode;

#[cfg(not(feature = "resvg"))]
pub(crate) fn encode(_svg: &str, _scale: f64) -> Result<Vec<u8>, String> {
    Err("PNG export requires seraplot to be built with the 'resvg' feature".to_string())
}

impl crate::Chart {
    pub(crate) fn to_png_bytes(&self, scale: f64) -> Result<Vec<u8>, String> {
        let svg = crate::plot::canvas_page::to_svg(&self.html)
            .or_else(|| self.to_svg())
            .ok_or("No SVG in chart (3D/WebGL charts have no SVG to rasterize)")?;

        encode(&svg, scale)
    }
}
