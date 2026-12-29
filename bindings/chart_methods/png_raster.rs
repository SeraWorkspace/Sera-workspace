#[cfg(feature = "resvg")]
mod native {
    use std::ops::Range;

    use resvg::tiny_skia::{
        Color, FillRule, Paint, PathBuilder, Pixmap, PremultipliedColorU8, Rect, Transform,
    };
    use resvg::usvg::Tree;

    use crate::core::fonts;
    use crate::plot::canvas_page::{Layer, Picture, Squares};

    const MARGIN: f32 = 16.0;
    const MIN_SCALE: f64 = 0.01;
    const MAX_PIXELS: f64 = 400_000_000.0;

    struct Frame {
        scale: f32,
        width: u32,
        height: u32,
    }

    impl Frame {
        fn new(size: (f32, f32), scale: f64) -> Result<Frame, String> {
            if !scale.is_finite() {
                return Err(format!("the scale of a PNG is a number above 0, not {scale}"));
            }

            let scale = scale.max(MIN_SCALE) as f32;
            let side = |length: f32| ((length + 2.0 * MARGIN) * scale).round().max(1.0);

            let width = side(size.0);
            let height = side(size.1);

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

    struct Canvas {
        frame: Frame,
        pixmap: Pixmap,
    }

    impl Canvas {
        fn new(size: (f32, f32), scale: f64) -> Result<Canvas, String> {
            let frame = Frame::new(size, scale)?;

            let mut pixmap = Pixmap::new(frame.width, frame.height).ok_or_else(|| {
                format!("a {} x {} PNG does not fit in memory", frame.width, frame.height)
            })?;

            pixmap.fill(Color::WHITE);

            Ok(Canvas { frame, pixmap })
        }

        fn draw(&mut self, tree: &Tree) {
            resvg::render(tree, self.frame.placement(), &mut self.pixmap.as_mut());
        }

        fn draw_squares(&mut self, squares: &Squares, color: [u8; 3]) {
            match Grid::new(&self.frame, squares) {
                Some(grid) => self.fill_grid(&grid, squares, color),
                None => self.fill_outline(squares, color),
            }
        }

        fn fill_grid(&mut self, grid: &Grid, squares: &Squares, [red, green, blue]: [u8; 3]) {
            let Some(ink) = PremultipliedColorU8::from_rgba(red, green, blue, 255) else {
                return;
            };

            let width = self.frame.width as usize;
            let sides = (self.frame.width as i64, self.frame.height as i64);
            let pixels = self.pixmap.pixels_mut();

            for point in &squares.points {
                let (columns, rows) = grid.cell(*point, sides);

                for row in rows {
                    pixels[row * width..][columns.clone()].fill(ink);
                }
            }
        }

        fn fill_outline(&mut self, squares: &Squares, [red, green, blue]: [u8; 3]) {
            let side = squares.side as f32;
            let mut outline = PathBuilder::new();

            for (x, y) in &squares.points {
                let corner = (f32::from(*x), f32::from(*y));

                if let Some(square) = Rect::from_xywh(corner.0, corner.1, side, side) {
                    outline.push_rect(square);
                }
            }

            let Some(outline) = outline.finish() else {
                return;
            };

            let mut paint = Paint::default();
            paint.set_color_rgba8(red, green, blue, 255);

            let place = self
                .frame
                .placement()
                .pre_translate(squares.left as f32, squares.top as f32);

            self.pixmap
                .fill_path(&outline, &paint, FillRule::Winding, place, None);
        }

        fn encode(&self) -> Result<Vec<u8>, String> {
            self.pixmap
                .encode_png()
                .map_err(|e| format!("failed to encode the PNG: {e}"))
        }
    }

    struct Grid {
        left: i64,
        top: i64,
        step: i64,
        side: i64,
    }

    impl Grid {
        fn new(frame: &Frame, squares: &Squares) -> Option<Grid> {
            let scale = f64::from(frame.scale);
            let margin = f64::from(MARGIN);

            let whole = |length: f64| {
                let pixels = length * scale;

                (pixels.fract() == 0.0).then_some(pixels as i64)
            };

            Some(Grid {
                left: whole(margin + squares.left)?,
                top: whole(margin + squares.top)?,
                step: whole(1.0)?,
                side: whole(squares.side)?,
            })
        }

        fn cell(&self, point: (i16, i16), sides: (i64, i64)) -> (Range<usize>, Range<usize>) {
            let span = |start: i64, at: i16, end: i64| {
                let from = start + i64::from(at) * self.step;
                let to = from + self.side;

                from.clamp(0, end) as usize..to.clamp(0, end) as usize
            };

            (
                span(self.left, point.0, sides.0),
                span(self.top, point.1, sides.1),
            )
        }
    }

    fn solid(color: &str) -> Option<[u8; 3]> {
        let digits = color.strip_prefix('#').filter(|digits| digits.len() == 6)?;
        let value = u32::from_str_radix(digits, 16).ok()?;
        let [_, red, green, blue] = value.to_be_bytes();

        Some([red, green, blue])
    }

    fn parsed(svg: &str) -> Result<Tree, String> {
        Tree::from_str(svg, &fonts::png::options())
            .map_err(|e| format!("chart SVG failed to parse: {e}"))
    }

    pub(crate) fn encode(svg: &str, scale: f64) -> Result<Vec<u8>, String> {
        let tree = parsed(svg)?;
        let size = (tree.size().width(), tree.size().height());

        let mut canvas = Canvas::new(size, scale)?;
        canvas.draw(&tree);

        canvas.encode()
    }

    pub(crate) fn encode_picture(picture: &Picture, scale: f64) -> Result<Vec<u8>, String> {
        let size = (picture.width as f32, picture.height as f32);
        let mut canvas = Canvas::new(size, scale)?;

        for layer in &picture.layers {
            match layer {
                Layer::Svg(shapes) => canvas.draw(&parsed(&picture.wrap(shapes))?),
                Layer::Squares(squares) => match solid(&squares.color) {
                    Some(color) => canvas.draw_squares(squares, color),
                    None => canvas.draw(&parsed(&picture.wrap(&squares.to_svg()))?),
                },
            }
        }

        canvas.encode()
    }

    #[cfg(test)]
    pub(crate) fn pixels(svg: &str, scale: f64) -> Result<Vec<u8>, String> {
        let tree = parsed(svg)?;
        let size = (tree.size().width(), tree.size().height());

        let mut canvas = Canvas::new(size, scale)?;
        canvas.draw(&tree);

        Ok(canvas.pixmap.take())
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

        fn scattered(side: f64, color: &str) -> Picture {
            let points = (0..4_000_i64)
                .map(|at| ((at * 37 % 80) as i16, (at * at % 41) as i16 - 1))
                .collect();

            let squares = Squares {
                left: 12.0,
                top: 7.0,
                side,
                color: color.to_string(),
                points,
            };

            let below = "<rect width=\"100\" height=\"60\" fill=\"#eeeeee\"/>";
            let above = "<path d=\"M0 0L100 60\" stroke=\"#0000ff\"/>";

            Picture {
                width: 100.0,
                height: 60.0,
                layers: vec![
                    Layer::Svg(below.to_string()),
                    Layer::Squares(squares),
                    Layer::Svg(above.to_string()),
                ],
            }
        }

        #[test]
        fn squares_are_painted_like_their_svg_at_every_scale() {
            for scale in [0.5, 0.75, 1.0, 1.3, 1.5, 2.0, 3.0] {
                for (side, color) in [(2.0, "#12ab34"), (3.0, "#000000"), (2.0, "teal")] {
                    let picture = scattered(side, color);
                    let painted = encode_picture(&picture, scale).unwrap();
                    let drawn = encode(&picture.to_svg(), scale).unwrap();

                    assert!(painted == drawn, "side {side}, {color}, scale {scale}");
                }
            }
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
pub(crate) use native::{encode, encode_picture};

#[cfg(all(test, feature = "resvg"))]
pub(crate) use native::pixels;

#[cfg(not(feature = "resvg"))]
pub(crate) fn encode(_svg: &str, _scale: f64) -> Result<Vec<u8>, String> {
    Err("PNG export requires seraplot to be built with the 'resvg' feature".to_string())
}

#[cfg(not(feature = "resvg"))]
pub(crate) fn encode_picture(
    picture: &crate::plot::canvas_page::Picture,
    scale: f64,
) -> Result<Vec<u8>, String> {
    encode(&picture.to_svg(), scale)
}

impl crate::Chart {
    pub(crate) fn to_png_bytes(&self, scale: f64) -> Result<Vec<u8>, String> {
        if let Some(picture) = crate::plot::canvas_page::picture(&self.html) {
            return encode_picture(&picture, scale);
        }

        let svg = self
            .to_svg()
            .ok_or("No SVG in chart (3D/WebGL charts have no SVG to rasterize)")?;

        encode(&svg, scale)
    }
}
