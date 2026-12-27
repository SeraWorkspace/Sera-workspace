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

pub(super) struct Scene(String);

impl Scene {
    pub(super) fn new(width: f64, height: f64) -> Self {
        let mut scene = Self(String::new());

        scene.add(format_args!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
             viewBox=\"0 0 {width} {height}\">\
             <rect width=\"{width}\" height=\"{height}\" fill=\"#ffffff\"/>"
        ));

        scene
    }

    pub(super) fn add(&mut self, shape: std::fmt::Arguments) {
        let _ = self.0.write_fmt(shape);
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
        self.0.push_str("</text>");
    }

    fn add_escaped(&mut self, text: &str) {
        for letter in text.chars() {
            match letter {
                '&' => self.0.push_str("&amp;"),
                '<' => self.0.push_str("&lt;"),
                '>' => self.0.push_str("&gt;"),
                control if control.is_control() => self.0.push(' '),
                other => self.0.push(other),
            }
        }
    }

    pub(super) fn finish(mut self) -> String {
        self.0.push_str("</svg>");
        self.0
    }
}
