use super::config::{ForestConfig, Pooling};
use super::study::{Measure, Study};
use crate::html::hover::HoverSlot;
use crate::ml::statistics::pooling::{shares, Effect, Synthesis};
use crate::plot::statistical::sheet::{
    significance, written, Axis, Cell, Curve, Directions, Guide, Mark, Row, Shape, Sheet, Side,
};

const PITCH: i32 = 24;
const LEAST_PITCH: i32 = 12;
const CHROME: i32 = 120;
const FOOTNOTE: i32 = 14;
const MOST_ROWS: usize = 120;
const LEAST_SQUARE: f64 = 2.6;
const MOST_SQUARE: f64 = 7.5;
const PLAIN_SQUARE: f64 = 4.0;
const GAP: f64 = 0.35;

pub struct Plot<'a> {
    cfg: &'a ForestConfig<'a>,
    measure: Measure,
    curves: Vec<Curve>,
    rows: Vec<Row>,
    estimates: Vec<Cell>,
    weights: Vec<Cell>,
    reached: Vec<f64>,
    down: f64,
    section: String,
    footnotes: Vec<String>,
    summary: Vec<String>,
}

impl<'a> Plot<'a> {
    pub fn new(cfg: &'a ForestConfig<'a>, series: usize) -> Self {
        let color = (cfg.color_hex > 0).then_some(cfg.color_hex);

        let curves = (0..series)
            .map(|at| Curve {
                color: color.filter(|_| at == 0),
                ..Curve::default()
            })
            .collect();

        Self {
            cfg,
            measure: Measure::new(cfg.ratio, cfg.confidence),
            curves,
            rows: Vec::new(),
            estimates: Vec::new(),
            weights: Vec::new(),
            reached: vec![cfg.reference],
            down: 0.0,
            section: String::new(),
            footnotes: Vec::new(),
            summary: Vec::new(),
        }
    }

    pub fn footnote(&mut self, text: String) {
        self.footnotes.push(text);
    }

    pub fn say(&mut self, text: String) {
        self.summary.push(text);
    }

    pub fn space(&mut self) {
        self.down += GAP;
        self.section.clear();
    }

    pub fn heading(&mut self, text: &str) {
        self.row(text, true, 0);
        self.section = text.to_string();
    }

    pub fn study(&mut self, study: &Study, series: usize, share: Option<f64>, indent: usize) {
        let at = self.row(&study.name, false, indent);

        let Some(value) = study.value else {
            return self.estimate(at, "not estimable".to_string(), false);
        };

        let text = self.text(value, study.interval);
        let shown = share.map(|share| format!("{:.1}%", share * 100.0));

        let mut slot = HoverSlot::new(&study.name).kv("Estimate", self.number(value));

        if !study.group.is_empty() {
            slot = slot.kv("Group", study.group.clone());
        }

        if let Some((low, high)) = study.interval {
            slot = slot.kv(self.interval_name(), self.range(low, high));
            self.curves[series].spans.push((at, low, high));
            self.reached.extend([low, high]);
        }

        if let Some(shown) = &shown {
            slot = slot.kv("Weight", shown.clone());
        }

        let size = match share {
            Some(share) => LEAST_SQUARE + (MOST_SQUARE - LEAST_SQUARE) * share.sqrt(),
            None => PLAIN_SQUARE,
        };

        let mark = Mark::new((value, at), slot).shaped(Shape::Square).sized(size);

        self.curves[series].marks.push(mark);
        self.reached.push(value);
        self.estimate(at, text, false);

        if let Some(text) = shown {
            self.weights.push(Cell { at, text, strong: false });
        }
    }

    pub fn pooled(&mut self, name: &str, effect: &Effect, series: usize, indent: usize) {
        let at = self.row(name, true, indent);
        let (low, high) = effect.interval(self.measure.spread);

        let (value, low, high) = (
            self.measure.outer(effect.value),
            self.measure.outer(low),
            self.measure.outer(high),
        );

        let against = Effect {
            value: effect.value - self.measure.inner(self.cfg.reference),
            ..*effect
        };

        let p = significance(against.p_value());
        let text = self.text(value, Some((low, high)));

        let owner = match self.section.as_str() {
            "" => name.to_string(),
            section => format!("{section}: {}", name.replacen("Pooled", "pooled", 1)),
        };

        let slot = HoverSlot::new(&owner)
            .kv("Estimate", self.number(value))
            .kv(self.interval_name(), self.range(low, high))
            .kv("No effect test", p.clone());

        let shape = Shape::Diamond { low, high };

        self.curves[series].marks.push(Mark::new((value, at), slot).shaped(shape));
        self.reached.extend([low, high]);
        self.say(format!("{owner}: {text}, {p}"));
        self.estimate(at, text, true);
    }

    pub fn draw(self) -> String {
        let high = self.down;
        let flip = |at: f64| high - at;

        let rows = self
            .rows
            .into_iter()
            .map(|row| Row { at: flip(row.at), ..row })
            .collect();

        let cells = |cells: Vec<Cell>| -> Vec<Cell> {
            cells
                .into_iter()
                .map(|cell| Cell { at: flip(cell.at), ..cell })
                .collect()
        };

        let axis = match self.measure.ratio {
            true => Axis::logarithmic("Ratio (log scale)", self.reached, 6),
            false => Axis::around("Effect", self.reached, 6),
        };

        let mut sheet = Sheet::new(axis, Axis::rows("Study", high.max(1.0), rows));
        let reference = self.cfg.reference;
        let heading = format!("Estimate [{}]", interval_name(self.cfg));

        sheet.guides = vec![Guide::new("", [(reference, 0.0), (reference, high)])];
        sheet.sides = vec![Side { title: heading, cells: cells(self.estimates) }];

        if !self.weights.is_empty() {
            let title = "Weight".to_string();

            sheet.sides.push(Side { title, cells: cells(self.weights) });
        }

        sheet.directions = Some(Directions {
            from: reference,
            lower: self.cfg.lower.to_string(),
            higher: self.cfg.higher.to_string(),
        });

        sheet.curves = self.curves;

        for curve in &mut sheet.curves {
            curve.marks.iter_mut().for_each(|mark| mark.at.1 = flip(mark.at.1));
            curve.spans.iter_mut().for_each(|span| span.0 = flip(span.0));
        }

        let look = ForestConfig {
            height: match self.cfg.height {
                0 => CHROME + (high * f64::from(PITCH)) as i32 + notes(self.footnotes.len()),
                height => height,
            },
            ..copied(self.cfg)
        };

        sheet.footnotes = self.footnotes;
        sheet.summary = Some(self.summary.join(". "));
        sheet.draw(&look)
    }

    fn row(&mut self, text: &str, strong: bool, indent: usize) -> f64 {
        let at = self.down + 0.5;

        self.down += 1.0;

        self.rows.push(Row {
            at,
            text: text.to_string(),
            strong,
            indent,
        });

        at
    }

    fn estimate(&mut self, at: f64, text: String, strong: bool) {
        self.estimates.push(Cell { at, text, strong });
    }

    fn number(&self, value: f64) -> String {
        number(value, self.measure.ratio)
    }

    fn range(&self, low: f64, high: f64) -> String {
        format!("{} to {}", self.number(low), self.number(high))
    }

    fn interval_name(&self) -> String {
        interval_name(self.cfg)
    }

    fn text(&self, value: f64, interval: Option<(f64, f64)>) -> String {
        match interval {
            Some((low, high)) => format!(
                "{} [{}, {}]",
                self.number(value),
                self.number(low),
                self.number(high),
            ),
            None => self.number(value),
        }
    }
}

fn copied<'a>(cfg: &ForestConfig<'a>) -> ForestConfig<'a> {
    ForestConfig { ..*cfg }
}

fn notes(lines: usize) -> i32 {
    match lines as i32 {
        0 => 0,
        lines => 6 + FOOTNOTE * lines,
    }
}

pub fn interval_name(cfg: &ForestConfig) -> String {
    let text = format!("{:.1}", cfg.confidence * 100.0);

    format!("{}% CI", text.trim_end_matches(".0"))
}

pub fn number(value: f64, ratio: bool) -> String {
    match value.abs() {
        size if size > 0.0 && size < 1e-4 => format!("{value:.1e}"),
        size if size > 0.0 && size < 0.01 && ratio => written(value, 3),
        size if size >= 1000.0 => written(value, 0),
        _ => written(value, 2),
    }
}

pub fn capacity(cfg: &ForestConfig, others: usize) -> usize {
    let rows = match cfg.height {
        0 => MOST_ROWS,
        height => ((height - CHROME) / LEAST_PITCH).clamp(1, MOST_ROWS as i32) as usize,
    };

    rows.saturating_sub(others).max(1)
}

pub fn strongest(studies: &[Study], most: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..studies.len()).collect();

    if order.len() > most {
        let error = |at: usize| studies[at].effect.map_or(f64::INFINITY, |effect| effect.error);

        order.sort_by(|&a, &b| error(a).total_cmp(&error(b)));
        order.truncate(most);
        order.sort_unstable();
    }

    order
}

pub fn effects(studies: &[Study]) -> Vec<Effect> {
    studies.iter().filter_map(|study| study.effect).collect()
}

pub fn weights(studies: &[Study], between: f64) -> Vec<Option<f64>> {
    let mut shares = shares(&effects(studies), between).into_iter();

    studies
        .iter()
        .map(|study| study.effect.and_then(|_| shares.next()))
        .collect()
}

pub fn variance_between(pooling: Pooling, found: Option<&Synthesis>) -> f64 {
    match (pooling, found) {
        (Pooling::Fixed, _) | (_, None) => 0.0,
        (_, Some(found)) => found.tau_squared,
    }
}

pub fn heterogeneity(found: &Synthesis) -> String {
    match found.heterogeneity {
        Some(test) => format!(
            "I² {:.1}%, tau² {}, Q {:.2}, df {}, {}",
            found.i_squared * 100.0,
            number(found.tau_squared, true),
            test.statistic,
            test.freedom,
            significance(test.p_value),
        ),
        None => "one study, no heterogeneity".to_string(),
    }
}

pub fn shown_of(shown: usize, studies: usize) -> Option<String> {
    (shown < studies).then(|| {
        format!("Showing the {shown} most precise of {studies} studies, all of them are counted.")
    })
}
