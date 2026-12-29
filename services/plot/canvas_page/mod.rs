mod column;
mod points;
mod scatter;
mod scene;
mod script;

pub(crate) use scene::Picture;
use scene::Scene;
#[cfg(feature = "resvg")]
pub(crate) use scene::{Layer, Squares};
use script::Script;

pub struct CanvasPage {
    pub name: &'static str,
    read: fn(Script) -> Option<Scene>,
}

inventory::collect!(CanvasPage);

pub(crate) fn picture(html: &str) -> Option<Picture> {
    let script = Script::of(html)?;

    inventory::iter::<CanvasPage>()
        .find_map(|page| (page.read)(script.clone()))
        .map(Scene::finish)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_svg(html: &str) -> Option<String> {
        picture(html).map(|picture| picture.to_svg())
    }
    use crate::plot::canvas_points::{render_canvas_points_html, CanvasPlotSpec, MODE_LINE};
    use crate::plot::default::scatter::render_scatter_canvas_html;

    const TITLE: &str = "L'été <b> & 東京";
    const COUNT: usize = 10_000;

    fn data() -> (Vec<f64>, Vec<f64>) {
        (0..COUNT)
            .map(|at| at as f64 / 100.0)
            .map(|x| (x, 1500.0 * x.sin()))
            .unzip()
    }

    fn line() -> String {
        let spec = CanvasPlotSpec {
            title: TITLE,
            width: 900,
            height: 420,
            x_label: "time",
            y_label: "price",
            gridlines: true,
            mode: MODE_LINE,
            color_hex: 0x12AB34,
        };

        let (x, y) = data();

        render_canvas_points_html(&spec, &x, &y)
    }

    fn scatter(groups: &[String], regression: bool) -> String {
        let (x, y) = data();

        render_scatter_canvas_html(
            TITLE,
            &x,
            &y,
            groups,
            &[0x6366F1, 0xF43F5E],
            "time",
            "price",
            0,
            900,
            540,
            true,
            regression,
            "linear",
        )
    }

    fn drawing(page: &str) -> &str {
        let (_, script) = page.split_once("function draw(){").unwrap();
        let end = ["var GQ=Math.min(", "draw();"].map(|next| script.find(next).unwrap());

        &script[..end[0].min(end[1])]
    }

    fn statements(drawing: &str) -> Vec<String> {
        let one_line = drawing.replace(['\r', '\n'], "");

        one_line
            .split_inclusive([';', '{'])
            .filter(|statement| !is_curve_point(statement))
            .map(str::to_string)
            .collect()
    }

    fn is_curve_point(statement: &str) -> bool {
        ["ctx.moveTo(", "ctx.lineTo("].iter().any(|call| {
            statement
                .strip_prefix(call)
                .map(|point| point.strip_prefix("view.x(").unwrap_or(point))
                .is_some_and(|point| point.starts_with(|digit: char| digit.is_ascii_digit()))
        })
    }

    fn assert_drawing_is(page: &str, known: &str) {
        let (_, known) = known.split_once("function draw(){").unwrap();

        assert_eq!(
            statements(drawing(page)),
            statements(known),
            "the browser draws another picture: \
             make the same change in services/plot/canvas_page, then update its .js file",
        );
    }

    #[test]
    fn a_large_line_keeps_its_points_texts_and_color() {
        let svg = to_svg(&line()).unwrap();

        assert!(svg.contains("L'été &lt;b&gt; &amp; 東京"));
        assert!(svg.contains(">time</text>") && svg.contains(">price</text>"));
        assert!(svg.contains("stroke=\"#12ab34\""));
        assert!(svg.contains(">1,500</text>") && svg.contains(">-1,500</text>"));

        let longest = svg.split('"').map(corners).max().unwrap();

        assert!((900..=5 * 900).contains(&longest), "{longest}");
    }

    fn furthest(svg: &str) -> f64 {
        svg.split(['M', 'h'])
            .filter_map(|step| step.split_once(' ')?.0.parse().ok())
            .fold(0.0, f64::max)
    }

    fn corners(path: &str) -> usize {
        path.matches(['M', 'L']).count()
    }

    #[test]
    fn a_large_scatter_draws_one_square_per_point() {
        let svg = to_svg(&scatter(&[], false)).unwrap();

        assert_eq!(svg.matches("h2v2h-2z").count(), COUNT);
        assert!(svg.contains(">n=10000</text>"));
        assert!(!svg.contains("stroke-dasharray"));
    }

    #[test]
    fn a_large_scatter_keeps_its_groups_and_its_trend() {
        let groups: Vec<String> = (0..COUNT).map(|at| format!("G{}", at % 2)).collect();
        let svg = to_svg(&scatter(&groups, true)).unwrap();

        assert_eq!(svg.matches("h2v2h-2z").count(), COUNT);
        assert_eq!(svg.matches("<circle").count(), 2);
        assert!(svg.contains(">G0</text>") && svg.contains(">G1</text>"));
        assert!(svg.contains("stroke-dasharray"));
        assert_eq!(furthest(&svg), 653.0);
    }

    #[test]
    fn a_page_without_a_canvas_is_left_to_its_svg() {
        assert!(to_svg("<html><body><svg></svg></body></html>").is_none());
        assert!(to_svg("<canvas id=\"c3d0c\"></canvas>").is_none());
    }

    #[test]
    fn the_drawing_follows_the_statements_of_the_browser() {
        let groups: Vec<String> = (0..COUNT).map(|at| format!("G{}", at % 2)).collect();

        assert_drawing_is(&line(), include_str!("points.js"));
        assert_drawing_is(&scatter(&groups, true), include_str!("scatter.js"));
    }
}
