mod declared;
mod flat;
#[cfg(test)]
mod golden;
mod groups;
mod joint;
mod markup;
mod relayout;
mod scene;
mod surface;
mod titles;

pub use groups::{log_groups, sort_groups};
pub use surface::{detect, Surface, SurfaceEntry};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Size(pub Option<i32>, pub Option<i32>);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TickAngle(pub Option<i32>, pub Option<i32>);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TitleStyle {
    pub visible: Option<bool>,
    pub color: Option<String>,
    pub size: Option<i32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Font {
    pub family: Option<String>,
    pub size: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxisHide {
    X,
    Y,
    Both,
    Spines,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Background {
    Color(String),
    Clear,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Caption(String),
    Watermark(String, f64),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartLayout {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub x_label: Option<String>,
    pub y_label: Option<String>,
    pub title_style: TitleStyle,
    pub size: Option<Size>,
    pub margin: Option<i32>,
    pub padding: Option<i32>,
    pub frame: Option<String>,
    pub font: Font,
    pub axes: Vec<AxisHide>,
    pub tick_angle: Option<TickAngle>,
    pub background: Option<Background>,
    pub notes: Vec<Note>,
}

type Step = fn(&ChartLayout, &dyn Surface, String) -> String;

fn with<T: ?Sized>(
    value: Option<&T>,
    html: String,
    render: impl FnOnce(String, &T) -> String,
) -> String {
    match value {
        Some(value) => render(html, value),
        None => html,
    }
}

const STEPS: [Step; 17] = [
    |l, s, h| with(l.title.as_deref(), h, |h, t| s.title(h, t)),
    |l, s, h| with(l.subtitle.as_deref(), h, |h, t| s.subtitle(h, t)),
    |l, s, h| with(l.x_label.as_deref(), h, |h, t| s.x_label(h, t)),
    |l, s, h| with(l.y_label.as_deref(), h, |h, t| s.y_label(h, t)),
    |l, s, h| with(l.title_style.visible.as_ref(), h, |h, on| s.title_visible(h, *on)),
    |l, s, h| with(l.title_style.color.as_deref(), h, |h, c| s.title_color(h, c)),
    |l, s, h| with(l.title_style.size.as_ref(), h, |h, px| s.title_size(h, *px)),
    |l, s, h| with(l.size.as_ref(), h, |h, size| s.size(h, size)),
    |l, s, h| with(l.margin.as_ref(), h, |h, px| s.margin(h, *px)),
    |l, s, h| with(l.padding.as_ref(), h, |h, px| s.padding(h, *px)),
    |l, s, h| with(l.frame.as_deref(), h, |h, c| s.frame(h, c)),
    |l, s, h| with(l.font.family.as_deref(), h, |h, name| s.font_family(h, name)),
    |l, s, h| with(l.font.size.as_ref(), h, |h, px| s.font_size(h, *px)),
    |l, s, h| l.axes.iter().fold(h, |h, axes| s.hide_axes(h, *axes)),
    |l, s, h| with(l.tick_angle.as_ref(), h, |h, angle| s.tick_angle(h, angle)),
    |l, s, h| with(l.background.as_ref(), h, |h, bg| s.background(h, bg)),
    |l, s, h| l.notes.iter().fold(h, |h, note| s.note(h, note)),
];

impl ChartLayout {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, text: &str) -> Self {
        self.title = Some(text.to_string());
        self
    }

    pub fn subtitle(mut self, text: &str) -> Self {
        self.subtitle = Some(text.to_string());
        self
    }

    pub fn x_label(mut self, text: &str) -> Self {
        self.x_label = Some(text.to_string());
        self
    }

    pub fn y_label(mut self, text: &str) -> Self {
        self.y_label = Some(text.to_string());
        self
    }

    pub fn title_visible(mut self, visible: bool) -> Self {
        self.title_style.visible = Some(visible);
        self
    }

    pub fn title_color(mut self, color: &str) -> Self {
        self.title_style.color = Some(color.to_string());
        self
    }

    pub fn title_size(mut self, px: i32) -> Self {
        self.title_style.size = Some(px);
        self
    }

    pub fn size(mut self, width: Option<i32>, height: Option<i32>) -> Self {
        self.size = Some(Size(width, height));
        self
    }

    pub fn margin(mut self, px: i32) -> Self {
        self.margin = Some(px);
        self
    }

    pub fn padding(mut self, px: i32) -> Self {
        self.padding = Some(px);
        self
    }

    pub fn frame(mut self, color: Option<&str>) -> Self {
        let color = match color {
            None | Some("none") | Some("transparent") | Some("") => "transparent",
            Some(c) => c,
        };

        self.frame = Some(color.to_string());
        self
    }

    pub fn font_family(mut self, name: &str) -> Self {
        self.font.family = Some(name.to_string());
        self
    }

    pub fn font_size(mut self, px: u32) -> Self {
        self.font.size = Some(px);
        self
    }

    pub fn hide_axes(mut self, axes: AxisHide) -> Self {
        self.axes.push(axes);
        self
    }

    pub fn tick_angle(mut self, x: Option<i32>, y: Option<i32>) -> Self {
        self.tick_angle = Some(TickAngle(x, y));
        self
    }

    pub fn background(mut self, color: Option<&str>) -> Self {
        self.background = color.map(|c| Background::Color(c.to_string()));
        self
    }

    pub fn clear_background(mut self) -> Self {
        self.background = Some(Background::Clear);
        self
    }

    pub fn caption(mut self, text: &str) -> Self {
        self.notes.push(Note::Caption(text.to_string()));
        self
    }

    pub fn watermark(mut self, text: &str, opacity: f64) -> Self {
        self.notes.push(Note::Watermark(text.to_string(), opacity));
        self
    }

    pub fn render(&self, html: String) -> String {
        let surface = detect(&html);

        STEPS.iter().fold(html, |html, step| step(self, surface, html))
    }
}

pub const LAYOUT_METHODS: [(&str, &str); 25] = [
    ("title", "title"),
    ("subtitle", "subtitle"),
    ("x_label", "x_label"),
    ("y_label", "y_label"),
    ("no_title", "title_style.visible"),
    ("show_title", "title_style.visible"),
    ("title_color", "title_style.color"),
    ("title_size", "title_style.size"),
    ("size", "size"),
    ("width_px", "size"),
    ("height_px", "size"),
    ("set_margin", "margin"),
    ("set_padding", "padding"),
    ("set_frame", "frame"),
    ("font", "font.family"),
    ("set_font_size", "font.size"),
    ("no_x_axis", "axes"),
    ("no_y_axis", "axes"),
    ("no_axes", "axes"),
    ("despine", "axes"),
    ("axis_label_angle", "tick_angle"),
    ("set_bg", "background"),
    ("no_background", "background"),
    ("caption", "notes"),
    ("watermark", "notes"),
];

impl crate::Chart {
    pub(crate) fn configure(&self, layout: ChartLayout) -> crate::Chart {
        self.propagate(layout.render(self.html.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAT: &str = concat!(
        "<html><head></head><body>",
        "<svg width=\"400\" height=\"300\" data-sp=\"40,30,320,220\">",
        "<text class=\"sp-ttl\">Old</text></svg>",
        "</body></html>"
    );

    const SCENE: &str = concat!(
        "<html><head></head><body><div id=\"c3d0\" class=\"c3w\"><canvas></canvas></div>",
        "</body></html>"
    );

    const JOINT: &str = concat!(
        "<html><head></head><body><p class=\"sp-joint-title\">Old</p>",
        "<div class=\"sp-joint-grid\"></div></body></html>"
    );

    #[test]
    fn each_output_shape_is_claimed_by_its_own_surface() {
        let names: Vec<&str> = [FLAT, SCENE, JOINT]
            .iter()
            .map(|html| detect(html).name())
            .collect();

        assert_eq!(names, ["svg", "scene", "joint"]);
    }

    #[test]
    fn one_layout_renders_every_field_it_carries_on_the_surface_it_finds() {
        let html = ChartLayout::new().title("Revenue").x_label("Month").render(FLAT.to_string());

        assert!(html.contains("class=\"sp-ttl\">Revenue</text>"));
        assert!(html.contains("class=\"sp-xl\">Month</text>"));
    }

    #[test]
    fn the_same_title_goes_through_the_3d_hook_and_the_joint_heading() {
        let scene = ChartLayout::new().title("T").render(SCENE.to_string());
        let joint = ChartLayout::new().title("T").render(JOINT.to_string());

        assert!(scene.contains("window['__sp3dCfg_c3d0']") && scene.contains("{\"title\":\"T\"}"));
        assert!(joint.contains("<p class=\"sp-joint-title\">T</p>"));
    }

    #[test]
    fn an_empty_layout_leaves_the_chart_untouched() {
        assert_eq!(ChartLayout::new().render(FLAT.to_string()), FLAT);
        assert_eq!(ChartLayout::new().background(None), ChartLayout::new());
    }

    #[test]
    fn a_missing_or_transparent_frame_colour_becomes_transparent() {
        for color in [None, Some("none"), Some(""), Some("transparent")] {
            assert_eq!(ChartLayout::new().frame(color).frame.as_deref(), Some("transparent"));
        }

        assert_eq!(ChartLayout::new().frame(Some("#111")).frame.as_deref(), Some("#111"));
    }

    #[test]
    fn methods_set_the_field_the_mapping_names() {
        let chart = crate::Chart { html: FLAT.to_string(), doc_str: "" };
        let direct = chart.configure(ChartLayout::new().title("Hello")).html;

        assert_eq!(chart.title("Hello").html, direct);
        assert!(LAYOUT_METHODS.contains(&("title", "title")));
    }
}
