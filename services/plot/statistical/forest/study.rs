use crate::ml::statistics::normal;
use crate::ml::statistics::pooling::Effect;
use crate::plot::chart_input::diagnostics;

#[derive(Clone, Copy, Debug)]
pub struct Measure {
    pub ratio: bool,
    pub spread: f64,
}

impl Measure {
    pub fn new(ratio: bool, confidence: f64) -> Self {
        Self {
            ratio,
            spread: normal::quantile((1.0 + confidence) / 2.0),
        }
    }

    pub fn inner(&self, value: f64) -> f64 {
        match self.ratio {
            true if value > 0.0 => value.ln(),
            true => f64::NAN,
            false => value,
        }
    }

    pub fn outer(&self, value: f64) -> f64 {
        match self.ratio {
            true => value.exp(),
            false => value,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Study {
    pub name: String,
    pub group: String,
    pub value: Option<f64>,
    pub interval: Option<(f64, f64)>,
    pub effect: Option<Effect>,
}

pub struct Columns<'a> {
    pub names: &'a [String],
    pub groups: &'a [String],
    pub values: &'a [f64],
    pub low: &'a [f64],
    pub high: &'a [f64],
}

impl Columns<'_> {
    pub fn read(&self, measure: Measure) -> Vec<Study> {
        let studies: Vec<Study> = (0..self.values.len()).map(|at| self.study(at, measure)).collect();

        explain(&studies, measure);
        studies
    }

    fn study(&self, at: usize, measure: Measure) -> Study {
        let value = Some(self.values[at]).filter(|&value| measure.inner(value).is_finite());
        let interval = value.and_then(|value| self.interval(at, value, measure));

        let effect = value.zip(interval).and_then(|(value, (low, high))| {
            let width = measure.inner(high) - measure.inner(low);

            Effect::new(measure.inner(value), width / (2.0 * measure.spread))
        });

        let name = self.names.get(at).filter(|name| !name.is_empty());

        Study {
            name: name.cloned().unwrap_or_else(|| format!("Study {}", at + 1)),
            group: self.groups.get(at).cloned().unwrap_or_default(),
            value,
            interval,
            effect,
        }
    }

    fn interval(&self, at: usize, value: f64, measure: Measure) -> Option<(f64, f64)> {
        let (low, high) = match (self.low, self.high) {
            ([], []) => return None,
            (low, []) => (low.get(at)?, low.get(at)?),
            ([], high) => (high.get(at)?, high.get(at)?),
            (low, high) => (low.get(at)?, high.get(at)?),
        };

        let ends = (value - low, value + high);

        let known = *low >= 0.0
            && *high >= 0.0
            && measure.inner(ends.0).is_finite()
            && measure.inner(ends.1).is_finite();

        known.then_some(ends)
    }
}

fn explain(studies: &[Study], measure: Measure) {
    let lost = studies.iter().filter(|study| study.value.is_none()).count();

    let bare = studies
        .iter()
        .filter(|study| study.value.is_some() && study.interval.is_none())
        .count();

    if lost > 0 {
        let reason = match measure.ratio {
            true => "no positive estimate, a ratio needs one",
            false => "no estimate",
        };

        diagnostics::note(format!("forest: {lost} rows have {reason}"));
    }

    if bare > 0 && bare + lost < studies.len() {
        diagnostics::note(format!(
            "forest: {bare} rows have no usable interval and take no part in the pooled effect",
        ));
    }
}
