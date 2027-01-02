use std::fmt::Write;

use super::column::shortest;
use super::scene::{Ink, Scene};
use super::script::{grouped, pixels, plain, round, Script};
use super::CanvasPage;
use crate::plot::canvas_points::MODE_LINE;

const TITLE: Ink = Ink::new("#1a202c", 15.0, "middle").bold();
const X_TICK: Ink = Ink::new("#6b7280", 9.0, "middle");
const Y_TICK: Ink = Ink::new("#6b7280", 9.0, "end");
const LABEL: Ink = Ink::new("#374151", 9.0, "middle");

const GRID: &str = "#e2e8f0";
const AXIS: &str = "#64748b";

const TICKS: u32 = 5;

struct Page {
    left: f64,
    top: f64,
    plot: (f64, f64),
    size: (f64, f64),
    x: Axis,
    y: Axis,
    line: bool,
    grid: bool,
    color: String,
    labels: (String, String),
    points: Vec<(i16, i16)>,
    title: Option<String>,
}

struct Axis {
    min: f64,
    range: f64,
    shown: (f64, f64),
}

impl Page {
    fn read(mut script: Script) -> Option<Self> {
        let [left, top, plot_w, plot_h, width, height] =
            script.numbers(["var pL", ",pT", ",pW", ",pH", ",W", ",H"])?;

        let [min_x, range_x] = script.numbers([",minX", ",rX"])?;
        let [min_y, max_y, range_y] = script.numbers([",minY", ",maxY", ",rY"])?;

        let [count, mode, grid] = script.numbers([",N", ",MODE", ",GL"])?;

        let color = script.text(",COLOR=")?;
        let labels = (script.text(",XL=")?, script.text(",YL=")?);

        script.skip("var PTS=b64('")?;

        let packed = script.until("'")?;
        let mut points = pixels(packed, script.lens())?;
        points.truncate(count as usize);

        let title = script.text("var TITLE=").filter(|title| !title.is_empty());

        Some(Self {
            left,
            top,
            plot: (plot_w, plot_h),
            size: (width, height),
            x: Axis {
                min: min_x,
                range: range_x,
                shown: (min_x, min_x + range_x),
            },
            y: Axis {
                min: min_y,
                range: range_y,
                shown: (max_y - range_y, max_y),
            },
            line: mode as i32 == MODE_LINE,
            grid: grid != 0.0,
            color,
            labels,
            points,
            title,
        })
    }

    fn draw(self) -> Scene {
        let mut scene = Scene::new(self.size.0, self.size.1);

        if let Some(title) = &self.title {
            scene.text(TITLE, (self.size.0 / 2.0, 22.0), title);
        }

        self.draw_ticks(&mut scene);
        self.draw_axes(&mut scene);
        self.draw_labels(&mut scene);
        self.draw_data(&mut scene);

        scene
    }

    fn bottom(&self) -> f64 {
        self.top + self.plot.1
    }

    fn right(&self) -> f64 {
        self.left + self.plot.0
    }

    fn draw_ticks(&self, scene: &mut Scene) {
        for tick in 0..=TICKS {
            let value = self.x.tick(tick);
            let x = self.left + self.x.share(value) * self.plot.0;

            if x < self.left - 1.0 || x > self.right() + 1.0 {
                continue;
            }

            if self.grid {
                scene.line(GRID, 1.0, (x, self.top), (x, self.bottom()));
            }

            scene.text(X_TICK, (x, self.bottom() + 14.0), &tick_text(value));
        }

        for tick in 0..=TICKS {
            let value = self.y.tick(tick);
            let y = self.bottom() - self.y.share(value) * self.plot.1;

            if y < self.top - 1.0 || y > self.bottom() + 1.0 {
                continue;
            }

            if self.grid {
                scene.line(GRID, 1.0, (self.left, y), (self.right(), y));
            }

            scene.text(Y_TICK, (self.left - 6.0, y + 3.0), &tick_text(value));
        }
    }

    fn draw_axes(&self, scene: &mut Scene) {
        scene.add(format_args!(
            "<path d=\"M{} {}V{}H{}\" fill=\"none\" stroke=\"{AXIS}\"/>",
            self.left,
            self.top,
            self.bottom(),
            self.right(),
        ));
    }

    fn draw_labels(&self, scene: &mut Scene) {
        let (x_label, y_label) = &self.labels;
        let middle = (self.left + self.plot.0 / 2.0, self.top + self.plot.1 / 2.0);

        if !x_label.is_empty() {
            scene.text(LABEL, (middle.0, self.size.1 - 6.0), x_label);
        }

        if !y_label.is_empty() {
            scene.upward_text(LABEL, (14.0, middle.1), y_label);
        }
    }

    fn draw_data(&self, scene: &mut Scene) {
        scene.add(format_args!(
            "<clipPath id=\"plot\"><rect width=\"{}\" height=\"{}\"/></clipPath>\
             <g transform=\"translate({} {})\" clip-path=\"url(#plot)\">",
            self.plot.0, self.plot.1, self.left, self.top,
        ));

        if self.line {
            scene.add(format_args!(
                "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.6\" \
                 stroke-miterlimit=\"10\"/>",
                outline(&shortest(&self.points)),
                self.color,
            ));
        } else {
            for (x, y) in &self.points {
                scene.add(format_args!(
                    "<circle cx=\"{x}\" cy=\"{y}\" r=\"2.2\" fill=\"{}\"/>",
                    self.color,
                ));
            }
        }

        scene.add(format_args!("</g>"));
    }
}

fn outline(points: &[(i16, i16)]) -> String {
    let mut path = String::with_capacity(points.len() * 8);

    for (at, (x, y)) in points.iter().enumerate() {
        let command = if at == 0 { 'M' } else { 'L' };
        let _ = write!(path, "{command}{x} {y}");
    }

    path
}

impl Axis {
    fn tick(&self, tick: u32) -> f64 {
        let (first, last) = self.shown;

        first + f64::from(tick) / f64::from(TICKS) * (last - first)
    }

    fn share(&self, value: f64) -> f64 {
        (value - self.min) / self.range
    }
}

fn tick_text(value: f64) -> String {
    if value.abs() >= 1000.0 {
        return grouped(round(value));
    }

    plain(round(value * 100.0) / 100.0)
}

inventory::submit! {
    CanvasPage {
        name: "points",
        read: |script| Page::read(script).map(Page::draw),
    }
}

#[cfg(all(test, feature = "resvg"))]
mod tests {
    use super::*;
    use crate::bindings::chart_methods::png_raster::pixels;

    const COUNT: usize = 50_000;

    fn stroke(points: &[(i16, i16)], scale: f64) -> Vec<u8> {
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"400\" height=\"300\">\
             <path d=\"{}\" fill=\"none\" stroke=\"#000000\" stroke-width=\"1.6\" \
             stroke-miterlimit=\"10\"/></svg>",
            outline(points),
        );

        pixels(&svg, scale).unwrap()
    }

    fn curve(height: fn(usize) -> f64) -> Vec<(i16, i16)> {
        (0..COUNT)
            .map(|at| ((at * 380 / COUNT) as i16 + 10, height(at) as i16))
            .collect()
    }

    #[test]
    fn a_shortened_line_covers_the_same_pixels() {
        let curves: [(&str, fn(usize) -> f64); 3] = [
            ("smooth", |at| 150.0 + 100.0 * (at as f64 / 900.0).sin()),
            ("jagged", |at| 20.0 + (at * 7919 % 997) as f64 / 4.0),
            ("bursts", |at| {
                let height = 150.0 + 60.0 * (at as f64 / 700.0).sin();

                height + if at % 911 == 0 { 70.0 } else { (at % 3) as f64 }
            }),
        ];

        for (name, height) in curves {
            let points = curve(height);

            for scale in [1.0, 1.5, 2.0] {
                let full = stroke(&points, scale);
                let short = stroke(&shortest(&points), scale);

                assert!(full == short, "{name} at scale {scale}");
            }
        }
    }
}
