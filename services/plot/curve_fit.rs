use crate::plot::statistical::scatter::regression::{fit_linear, fit_logistic, fit_poly2};

const KNOTS: usize = 80;
const LOWESS_SPAN: f64 = 0.6;

type Predict = Box<dyn Fn(f64) -> f64>;

pub struct Curve {
    predict: Predict,
    pub equation: String,
    pub starts_at: f64,
}

struct Model(&'static [&'static str], fn(&[f64], &[f64]) -> Option<Curve>);

const MODELS: &[Model] = &[
    Model(&["linear", "lin", "ols"], linear),
    Model(&["polynomial2", "poly2", "quadratic", "poly", "polynomial"], quadratic),
    Model(&["logistic", "logit"], logistic),
    Model(&["log", "logarithmic", "ln"], logarithmic),
    Model(&["exp", "exponential"], exponential),
    Model(&["lowess", "loess", "smooth"], lowess),
];

impl Curve {
    fn new(equation: String, predict: impl Fn(f64) -> f64 + 'static) -> Self {
        Self {
            predict: Box::new(predict),
            equation,
            starts_at: f64::NEG_INFINITY,
        }
    }

    fn from(mut self, starts_at: f64) -> Self {
        self.starts_at = starts_at;
        self
    }

    pub fn at(&self, x: f64) -> f64 {
        (self.predict)(x)
    }

    pub fn sample(&self, from: f64, to: f64, steps: usize) -> Vec<(f64, f64)> {
        let from = from.max(self.starts_at);
        let step = (to - from) / steps as f64;

        (0..=steps)
            .map(|k| from + step * k as f64)
            .map(|x| (x, self.at(x)))
            .filter(|(_, y)| y.is_finite())
            .collect()
    }
}

pub fn fit(kind: &str, xs: &[f64], ys: &[f64]) -> Option<Curve> {
    let (xs, ys) = pairs(xs, ys, |x, y| x.is_finite() && y.is_finite());
    let Model(_, build) = MODELS
        .iter()
        .find(|Model(names, _)| names.contains(&kind))
        .unwrap_or(&MODELS[0]);

    build(&xs, &ys)
}

fn pairs(xs: &[f64], ys: &[f64], keep: fn(f64, f64) -> bool) -> (Vec<f64>, Vec<f64>) {
    xs.iter()
        .zip(ys)
        .filter(|(&x, &y)| keep(x, y))
        .map(|(&x, &y)| (x, y))
        .unzip()
}

fn linear(xs: &[f64], ys: &[f64]) -> Option<Curve> {
    let (slope, intercept, r2) = fit_linear(xs, ys)?;
    let equation = format!("y = {slope:.3}x + {intercept:.3}   R² = {r2:.3}");

    Some(Curve::new(equation, move |x| intercept + slope * x))
}

fn quadratic(xs: &[f64], ys: &[f64]) -> Option<Curve> {
    let (c0, c1, c2) = fit_poly2(xs, ys)?;
    let equation = format!("y = {c2:.3}x² + {c1:.3}x + {c0:.3}");

    Some(Curve::new(equation, move |x| c0 + c1 * x + c2 * x * x))
}

fn logistic(xs: &[f64], ys: &[f64]) -> Option<Curve> {
    let (b0, b1) = fit_logistic(xs, ys)?;
    let equation = format!("p = σ({b0:.3} + {b1:.3}x)");

    Some(Curve::new(equation, move |x| 1.0 / (1.0 + (-(b0 + b1 * x)).exp())))
}

fn logarithmic(xs: &[f64], ys: &[f64]) -> Option<Curve> {
    let (xs, ys) = pairs(xs, ys, |x, _| x > 0.0);
    let logs: Vec<f64> = xs.iter().map(|x| x.ln()).collect();
    let (slope, intercept, _) = fit_linear(&logs, &ys)?;
    let start = xs.iter().copied().fold(f64::INFINITY, f64::min).max(1e-9);
    let equation = format!("y = {slope:.3}·ln(x) + {intercept:.3}");
    let curve = Curve::new(equation, move |x| intercept + slope * x.max(1e-9).ln());

    Some(curve.from(start))
}

fn exponential(xs: &[f64], ys: &[f64]) -> Option<Curve> {
    let (xs, ys) = pairs(xs, ys, |_, y| y > 0.0);
    let logs: Vec<f64> = ys.iter().map(|y| y.ln()).collect();
    let (rate, intercept, _) = fit_linear(&xs, &logs)?;
    let scale = intercept.exp();
    let equation = format!("y = {scale:.3}·e^({rate:.3}x)");

    Some(Curve::new(equation, move |x| scale * (rate * x).exp()))
}

fn lowess(xs: &[f64], ys: &[f64]) -> Option<Curve> {
    let low = xs.iter().copied().fold(f64::INFINITY, f64::min);
    let high = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    if xs.len() < 3 || high <= low {
        return linear(xs, ys);
    }

    let step = (high - low) / KNOTS as f64;
    let knots: Vec<f64> = (0..=KNOTS)
        .map(|k| local_line(xs, ys, low + step * k as f64))
        .collect();

    Some(Curve::new("LOWESS".into(), move |x| {
        let at = ((x - low) / step).clamp(0.0, KNOTS as f64);
        let left = (at as usize).min(KNOTS - 1);
        let part = at - left as f64;

        knots[left] * (1.0 - part) + knots[left + 1] * part
    }))
}

fn local_line(xs: &[f64], ys: &[f64], at: f64) -> f64 {
    let mut gaps: Vec<f64> = xs.iter().map(|x| (x - at).abs()).collect();
    let near = ((xs.len() as f64 * LOWESS_SPAN).ceil() as usize).clamp(3, xs.len());
    let (_, reach, _) = gaps.select_nth_unstable_by(near - 1, f64::total_cmp);
    let reach = reach.max(1e-12) * 1.0001;

    let mut sums = [0.0f64; 5];
    for (x, y) in xs.iter().zip(ys) {
        let gap = ((x - at).abs() / reach).min(1.0);
        let weight = (1.0 - gap.powi(3)).powi(3);
        let shift = x - at;
        let terms = [1.0, shift, *y, shift * shift, shift * y];

        for (sum, term) in sums.iter_mut().zip(terms) {
            *sum += weight * term;
        }
    }

    let [w, wx, wy, wxx, wxy] = sums;
    let spread = w * wxx - wx * wx;

    if spread.abs() < 1e-12 {
        wy / w.max(1e-12)
    } else {
        (wy * wxx - wx * wxy) / spread
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const XS: [f64; 6] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];

    fn gap(kind: &str, truth: fn(f64) -> f64) -> f64 {
        let ys: Vec<f64> = XS.iter().map(|&x| truth(x)).collect();
        let curve = fit(kind, &XS, &ys).expect("a curve");

        XS.iter()
            .zip(&ys)
            .map(|(&x, y)| (curve.at(x) - y).abs())
            .fold(0.0, f64::max)
    }

    #[test]
    fn every_model_recovers_the_shape_it_describes() {
        assert!(gap("linear", |x| 2.0 * x + 1.0) < 1e-6);
        assert!(gap("poly", |x| x * x - x) < 1e-6);
        assert!(gap("log", |x| 3.0 * x.ln() + 1.0) < 1e-6);
        assert!(gap("exp", |x| 2.0 * (0.4 * x).exp()) < 1e-6);
        assert!(gap("lowess", |x| 2.0 * x + 1.0) < 1e-6);
    }

    #[test]
    fn missing_values_do_not_reach_the_fit() {
        let curve = fit("linear", &[1.0, f64::NAN, 3.0], &[2.0, 9.0, 6.0]).expect("a curve");

        assert!((curve.at(2.0) - 4.0).abs() < 1e-9);
    }

    #[test]
    fn too_few_points_give_no_curve() {
        for Model(names, _) in MODELS {
            assert!(fit(names[0], &[], &[]).is_none() || names[0] == "logistic");
        }
    }
}
