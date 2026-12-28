use std::fmt::Write;

use super::scene::{Ink, Scene};
use super::script::{fixed, plain, points, round, Script};
use super::CanvasPage;
use crate::plot::interaction::Lens;

const TITLE: Ink = Ink::new("#1a202c", 14.0, "middle").bold();
const X_TICK: Ink = Ink::new("#6b7280", 9.0, "middle");
const Y_TICK: Ink = Ink::new("#6b7280", 9.0, "end");
const LABEL: Ink = Ink::new("#374151", 11.0, "middle");
const COUNT: Ink = Ink::new("#6b7280", 10.0, "start");
const LEGEND: Ink = Ink::new("#374151", 11.0, "start");

const GRID: &str = "#e2e8f0";
const AXIS: &str = "#cbd5e1";
const TREND: &str = "#ef4444";

const TICKS: u32 = 5;
const LEGEND_ROW: f64 = 22.0;

struct Page {
    left: f64,
    top: f64,
    plot: (f64, f64),
    size: (f64, f64),
    min: (f64, f64),
    range: (f64, f64),
    count: f64,
    groups: Vec<Vec<(i32, i32)>>,
    colors: Vec<String>,
    names: Vec<String>,
    grid: bool,
    y_label: Option<String>,
    x_label: Option<String>,
    title: Option<String>,
    trend: Option<String>,
}

impl Page {
    fn read(mut script: Script) -> Option<Self> {
        let [left, top, plot_w, plot_h, width, height] =
            script.numbers(["var pL", ",pT", ",pW", ",pH", ",W", ",H"])?;

        let [min_x, min_y, range_x, range_y, count] =
            script.numbers([",minX", ",minY", ",rX", ",rY", ",N"])?;

        let lens = script.lens();
        let packed = script.texts("GD")?;
        let groups = packed
            .iter()
            .map(|group| pixels(group, lens))
            .collect::<Option<_>>()?;

        Some(Self {
            left,
            top,
            plot: (plot_w, plot_h),
            size: (width, height),
            min: (min_x, min_y),
            range: (range_x, range_y),
            count,
            groups,
            colors: script.texts("GC")?,
            names: script.texts("GN")?,
            grid: script.number("var GL")? != 0.0,
            y_label: script.text(concat!(
                "ctx.rotate(-Math.PI/2);ctx.font='11px Arial';ctx.fillStyle='#374151';",
                "ctx.textAlign='center';ctx.fillText(",
            )),
            x_label: script.text(concat!(
                "ctx.font='11px Arial';ctx.fillStyle='#374151';",
                "ctx.textAlign='center';ctx.fillText(",
            )),
            title: script.text(concat!(
                "ctx.font='700 14px -apple-system,Arial,sans-serif';ctx.fillStyle='#1a202c';",
                "ctx.textAlign='center';ctx.fillText(",
            )),
            trend: trend(&mut script, lens, (left, top)),
        })
    }

    fn draw(self) -> Scene {
        let mut scene = Scene::new(self.size.0, self.size.1);

        self.draw_grid(&mut scene);
        self.draw_axes(&mut scene);
        self.draw_ticks(&mut scene);
        self.draw_labels(&mut scene);
        self.draw_groups(&mut scene);
        self.draw_trend(&mut scene);
        self.draw_legend(&mut scene);

        scene
    }

    fn bottom(&self) -> f64 {
        self.top + self.plot.1
    }

    fn right(&self) -> f64 {
        self.left + self.plot.0
    }

    fn draw_grid(&self, scene: &mut Scene) {
        if !self.grid {
            return;
        }

        for tick in 1..=TICKS {
            let y = self.top + round((1.0 - share(tick)) * self.plot.1);

            scene.line(GRID, 0.5, (self.left, y), (self.right(), y));
        }
    }

    fn draw_axes(&self, scene: &mut Scene) {
        let corner = (self.left, self.bottom());

        scene.line(AXIS, 1.0, (self.left, self.top), corner);
        scene.line(AXIS, 1.0, corner, (self.right(), self.bottom()));
    }

    fn draw_ticks(&self, scene: &mut Scene) {
        for tick in 0..=TICKS {
            let y = self.top + round((1.0 - share(tick)) * self.plot.1);
            let value = self.min.1 + share(tick) * self.range.1;

            scene.text(Y_TICK, (self.left - 4.0, y + 3.0), &tick_text(value));
        }

        for tick in 0..=TICKS {
            let x = self.left + round(share(tick) * self.plot.0);
            let value = self.min.0 + share(tick) * self.range.0;

            scene.text(X_TICK, (x, self.bottom() + 14.0), &tick_text(value));
        }
    }

    fn draw_labels(&self, scene: &mut Scene) {
        let middle = (self.left + self.plot.0 / 2.0, self.top + self.plot.1 / 2.0);

        if let Some(label) = &self.y_label {
            scene.upward_text(LABEL, (14.0, middle.1), label);
        }

        if let Some(label) = &self.x_label {
            scene.text(LABEL, (middle.0, self.size.1 - 4.0), label);
        }

        if let Some(title) = &self.title {
            scene.text(TITLE, (self.size.0 / 2.0, 22.0), title);
        }
    }

    fn draw_groups(&self, scene: &mut Scene) {
        for (points, color) in self.groups.iter().zip(&self.colors) {
            scene.add(format_args!(
                "<path transform=\"translate({} {})\" fill=\"{color}\" d=\"{}\"/>",
                self.left,
                self.top,
                squares(points),
            ));
        }
    }

    fn draw_trend(&self, scene: &mut Scene) {
        if let Some(path) = &self.trend {
            scene.add(format_args!(
                "<path d=\"{path}\" fill=\"none\" stroke=\"{TREND}\" stroke-width=\"2\" \
                 stroke-miterlimit=\"10\" stroke-dasharray=\"8 4\"/>",
            ));
        }
    }

    fn draw_legend(&self, scene: &mut Scene) {
        let count = format!("n={}", self.count);

        scene.text(COUNT, (self.left + 4.0, self.bottom() - 8.0), &count);

        let x = self.right() + 12.0;

        for (row, (name, color)) in self.names.iter().zip(&self.colors).enumerate() {
            let y = self.top + 8.0 + row as f64 * LEGEND_ROW;

            scene.add(format_args!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"6\" fill=\"{color}\"/>",
                x + 6.0,
                y + 6.0,
            ));

            scene.text(LEGEND, (x + 17.0, y + 11.0), name);
        }
    }
}

fn share(tick: u32) -> f64 {
    f64::from(tick) / f64::from(TICKS)
}

fn pixels(packed: &str, lens: Lens) -> Option<Vec<(i32, i32)>> {
    let place = |value: i16| lens.unpack(i32::from(value));

    Some(
        points(packed)?
            .into_iter()
            .map(|(x, y)| (place(x), place(y)))
            .collect(),
    )
}

fn squares(points: &[(i32, i32)]) -> String {
    let mut path = String::with_capacity(points.len() * 18);

    for (x, y) in points {
        let _ = write!(path, "M{x} {y}h2v2h-2z");
    }

    path
}

fn trend(script: &mut Script, lens: Lens, corner: (f64, f64)) -> Option<String> {
    script.skip("ctx.setLineDash([8,4]);ctx.beginPath();")?;

    let curve = script.until("ctx.stroke()")?;

    curve
        .split_terminator(';')
        .enumerate()
        .map(|(at, step)| {
            let (x, y) = step.split_once('(')?.1.strip_suffix(')')?.split_once(',')?;
            let command = if at == 0 { 'M' } else { 'L' };

            Some(format!(
                "{command}{},{}",
                placed(x, "view.x(", lens, corner.0)?,
                placed(y, "view.y(", lens, corner.1)?,
            ))
        })
        .collect()
}

fn placed(text: &str, view: &str, lens: Lens, start: f64) -> Option<f64> {
    let Some(value) = text.strip_prefix(view) else {
        return text.parse().ok();
    };

    let value = value.strip_suffix(')')?.parse().ok()?;

    Some(start + f64::from(lens.unpack(value)))
}

fn tick_text(value: f64) -> String {
    if value >= 1000.0 {
        return plain(round(value));
    }

    fixed(value)
}

inventory::submit! {
    CanvasPage {
        name: "scatter",
        read: |script| Page::read(script).map(Page::draw),
    }
}
