use std::fmt::Write;

#[derive(Clone, Copy)]
pub(super) struct Ink {
    pub color: &'static str,
    pub size: f64,
    pub weight: u32,
    pub family: &'static str,
    pub anchor: &'static str,
}

impl Ink {
    pub(super) const fn new(color: &'static str, size: f64, anchor: &'static str) -> Self {
        Self {
            color,
            size,
            weight: 400,
            family: "Arial, sans-serif",
            anchor,
        }
    }

    pub(super) const fn bold(self) -> Self {
        Self {
            weight: 700,
            ..self
        }
    }
}

pub(crate) struct Squares {
    pub left: f64,
    pub top: f64,
    pub side: f64,
    pub color: String,
    pub points: Vec<(i16, i16)>,
}

impl Squares {
    pub(crate) fn to_svg(&self) -> String {
        let Self {
            left,
            top,
            side,
            color,
            points,
        } = self;

        let mut text = String::with_capacity(80 + points.len() * 18);

        let _ = write!(
            text,
            "<path transform=\"translate({left} {top})\" fill=\"{color}\" d=\""
        );

        for (x, y) in points {
            let _ = write!(text, "M{x} {y}h{side}v{side}h-{side}z");
        }

        text.push_str("\"/>");
        text
    }
}

pub(crate) enum Layer {
    Svg(String),
    Squares(Squares),
}

pub(crate) struct Picture {
    pub width: f64,
    pub height: f64,
    pub layers: Vec<Layer>,
}

impl Picture {
    pub(crate) fn wrap(&self, shapes: &str) -> String {
        let Self { width, height, .. } = self;

        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
             viewBox=\"0 0 {width} {height}\">{shapes}</svg>"
        )
    }

    pub(crate) fn to_svg(&self) -> String {
        let mut shapes = String::new();

        for layer in &self.layers {
            match layer {
                Layer::Svg(text) => shapes.push_str(text),
                Layer::Squares(squares) => shapes.push_str(&squares.to_svg()),
            }
        }

        self.wrap(&shapes)
    }
}

pub(super) struct Scene {
    picture: Picture,
    shapes: String,
}

impl Scene {
    pub(super) fn new(width: f64, height: f64) -> Self {
        let mut scene = Self {
            picture: Picture {
                width,
                height,
                layers: Vec::new(),
            },
            shapes: String::new(),
        };

        scene.add(format_args!(
            "<rect width=\"{width}\" height=\"{height}\" fill=\"#ffffff\"/>"
        ));

        scene
    }

    pub(super) fn add(&mut self, shape: std::fmt::Arguments) {
        let _ = self.shapes.write_fmt(shape);
    }

    pub(super) fn squares(&mut self, squares: Squares) {
        self.close_shapes();
        self.picture.layers.push(Layer::Squares(squares));
    }

    fn close_shapes(&mut self) {
        if !self.shapes.is_empty() {
            let shapes = std::mem::take(&mut self.shapes);
            self.picture.layers.push(Layer::Svg(shapes));
        }
    }

    pub(super) fn line(&mut self, color: &str, width: f64, from: (f64, f64), to: (f64, f64)) {
        let ends = [from.0, from.1, to.0, to.1];

        if ends.iter().all(|end| end.is_finite()) {
            self.add(format_args!(
                "<path d=\"M{} {}L{} {}\" fill=\"none\" stroke=\"{color}\" \
                 stroke-width=\"{width}\"/>",
                ends[0], ends[1], ends[2], ends[3],
            ));
        }
    }

    pub(super) fn text(&mut self, ink: Ink, at: (f64, f64), text: &str) {
        if at.0.is_finite() && at.1.is_finite() {
            self.placed_text(ink, format_args!("translate({} {})", at.0, at.1), text);
        }
    }

    pub(super) fn upward_text(&mut self, ink: Ink, at: (f64, f64), text: &str) {
        self.placed_text(
            ink,
            format_args!("translate({} {}) rotate(-90)", at.0, at.1),
            text,
        );
    }

    fn placed_text(&mut self, ink: Ink, place: std::fmt::Arguments, text: &str) {
        let Ink {
            color,
            size,
            weight,
            family,
            anchor,
        } = ink;

        self.add(format_args!(
            "<text transform=\"{place}\" fill=\"{color}\" font-size=\"{size}\" \
             font-weight=\"{weight}\" font-family=\"{family}\" text-anchor=\"{anchor}\" \
             xml:space=\"preserve\">",
        ));

        self.add_escaped(text);
        self.shapes.push_str("</text>");
    }

    fn add_escaped(&mut self, text: &str) {
        for letter in text.chars() {
            match letter {
                '&' => self.shapes.push_str("&amp;"),
                '<' => self.shapes.push_str("&lt;"),
                '>' => self.shapes.push_str("&gt;"),
                control if control.is_control() => self.shapes.push(' '),
                other => self.shapes.push(other),
            }
        }
    }

    pub(super) fn finish(mut self) -> Picture {
        self.close_shapes();
        self.picture
    }
}
